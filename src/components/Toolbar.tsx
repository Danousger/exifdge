import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { ImageFileWithMatch, ExifEntry } from "../App";

interface Props {
  images: ImageFileWithMatch[];
  setImages: (imgs: ImageFileWithMatch[]) => void;
  selectedIndex: number;
  setSelectedIndex: (i: number) => void;
  outputFolder: string;
  setOutputFolder: (f: string) => void;
  showMsg: (m: string, err?: boolean) => void;
  saving: boolean;
  setSaving: (v: boolean) => void;
  onSortByName: () => void;
}

const DEFAULT_PATTERN = "{Index}_{DateTimeOriginal}_{Make}_{ImageNumber}";

function sanitizeFilename(s: string): string {
  return s
    .replace(/[:]/g, "")           // strip colons
    .replace(/\s+/g, "_")          // spaces → underscores
    .replace(/[\\\/*?"<>|()]/g, "") // remove illegal chars
    .replace(/_+/g, "_")           // collapse underscores
    .replace(/^_|_$/g, "")         // trim leading/trailing _
    .slice(0, 120);                // reasonable max length
}

/** Resolve {FieldName} / {Index} placeholders against image EXIF */
function resolvePattern(pattern: string, img: ImageFileWithMatch, index: number): string {
  return pattern.replace(/\{(\w+)\}/g, (_, field: string) => {
    // Built-in: {Index} = 1-based position in list, zero-padded to 3 digits
    if (field === "Index") return String(index + 1).padStart(3, "0");
    const entry = img.exif.find(e => e.tag === field);
    if (!entry) return ""; // field not found → remove placeholder
    let val = entry.value;
    // Reformat DateTimeOriginal: "2026:04:15 08:28:49" → "20260415_082849"
    if (field === "DateTimeOriginal") {
      val = val.replace(/[:\s]/g, (ch: string) => ch === " " ? "_" : "");
    }
    // Reformat ImageNumber: pad to 3 digits
    if (field === "ImageNumber") {
      const n = parseInt(val, 10);
      if (!isNaN(n)) val = String(n).padStart(3, "0");
    }
    return sanitizeFilename(val);
  });
}

export default function Toolbar({
  images, setImages, selectedIndex, setSelectedIndex,
  outputFolder, setOutputFolder, showMsg, saving, setSaving, onSortByName,
}: Props) {
  const [filenamePattern, setFilenamePattern] = useState(DEFAULT_PATTERN);
  const selectedImage = selectedIndex >= 0 ? images[selectedIndex] : null;
  const namePreview = selectedImage ? resolvePattern(filenamePattern, selectedImage, selectedIndex) : "";

  // ── 导入图片（跳过缩略图生成，延迟加载）──
  const handleImportImages = async () => {
    try {
      const selected = await open({
        multiple: true,
        filters: [{ name: "图片", extensions: ["tif", "tiff", "jpg", "jpeg", "png"] }],
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      if (paths.length === 0) return;

      showMsg(`正在导入 ${paths.length} 张图片...`);
      const newImages: ImageFileWithMatch[] = [];

      for (const path of paths) {
        const name = path.replace(/^.*[\\/]/, "");
        try {
          let exif: ExifEntry[] = [];
          try { exif = await invoke<ExifEntry[]>("read_image_exif", { path }); }
          catch { /* 无 EXIF 数据 */ }

          // 不生成缩略图，导入后按需加载
          newImages.push({ name, path, base64: "", exif, jsonMatchIndex: -1, dimensions: "" });
        } catch (e) {
          showMsg(`读取失败: ${name}`, true);
        }
      }

      if (newImages.length > 0) {
        const updated = [...images, ...newImages];
        setImages(updated);
        if (selectedIndex < 0) setSelectedIndex(updated.length - newImages.length);
        showMsg(`已导入 ${newImages.length} 张图片`);
      }
    } catch (e) { showMsg(`导入失败: ${e}`, true); }
  };

  // ── 导入 JSON ──
  const handleImportJson = async () => {
    try {
      const selected = await open({ multiple: false, filters: [{ name: "JSON", extensions: ["json"] }] });
      if (!selected) return;

      const data = await invoke<any>("read_json_file", { path: selected as string });
      const entriesArray: Record<string, unknown>[] = Array.isArray(data) ? data : [data];
      showMsg(`JSON 包含 ${entriesArray.length} 条 EXIF 记录`);

      if (images.length === 0) { showMsg("请先导入图片", true); return; }

      const updated = images.map((img, i) => {
        if (i >= entriesArray.length) return img;
        const jsonExif = entriesArray[i];
        const exifEntries: ExifEntry[] = [];
        for (const [tag, value] of Object.entries(jsonExif)) {
          if (tag === "SourceFile") continue;
          exifEntries.push({ tag, value: typeof value === "number" ? String(value) : String(value) });
        }
        return { ...img, exif: exifEntries, jsonMatchIndex: i };
      });
      setImages(updated);
      showMsg(`已按顺序匹配到前 ${Math.min(entriesArray.length, updated.length)} 张图片`);
    } catch (e) { showMsg(`JSON 导入失败: ${e}`, true); }
  };

  // ── 输出目录 ──
  const handleSelectOutput = async () => {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (selected) { setOutputFolder(selected as string); showMsg(`输出目录: ${selected}`); }
    } catch (e) { showMsg(`选择文件夹失败: ${e}`, true); }
  };

  // ── 保存 ──
  const handleSave = async () => {
    if (images.length === 0) { showMsg("没有可保存的图片", true); return; }
    if (!outputFolder) { showMsg("请先选择输出目录", true); return; }

    setSaving(true);
    let saved = 0, failed = 0, skipped = 0;

    for (let i = 0; i < images.length; i++) {
      const img = images[i];
      if (img.exif.length === 0) { skipped++; continue; }
      // Resolve filename from pattern; fallback to original if empty
      const resolved = resolvePattern(filenamePattern, img, i).replace(/^_+|_+$/g, "").replace(/_+/g, "_");
      const baseName = resolved || img.name.replace(/\.[^.]+$/, "");
      const ext = img.name.split(".").pop() || "tif";
      const outPath = `${outputFolder}/${baseName}.${ext}`;
      try {
        await invoke("write_image_exif", { inputPath: img.path, outputPath: outPath, entries: img.exif });
        saved++;
      } catch (e) { failed++; showMsg(`保存失败 "${img.name}": ${e}`, true); }
    }
    const parts = [`成功: ${saved}`];
    if (failed > 0) parts.push(`失败: ${failed}`);
    if (skipped > 0) parts.push(`跳过(无EXIF): ${skipped}`);
    showMsg(parts.join("  |  "));
    setSaving(false);
  };

  const canSave = !saving && images.length > 0 && outputFolder.length > 0;

  return (
    <div className="toolbar">
      <button className="btn-primary" onClick={handleImportImages}>导入图片</button>
      <button className="btn-secondary" onClick={handleImportJson}>导入 JSON</button>
      <button className="btn-secondary" onClick={onSortByName} disabled={images.length < 2}>排序 A-Z</button>

      <span className="tbl-sep" />

      <button className="btn-secondary" onClick={handleSelectOutput}>
        {outputFolder ? "输出目录" : "选择输出目录"}
      </button>
      {outputFolder && <span className="path-hint" title={outputFolder}>{outputFolder.replace(/^.*[\\/]/, "")}</span>}

      <span className="tbl-sep" />

      <div className="pattern-group">
        <input
          className="pattern-input"
          type="text"
          value={filenamePattern}
          onChange={(e) => setFilenamePattern(e.target.value)}
          title="命名格式: {DateTimeOriginal}_{Make}_{ImageNumber}"
          placeholder={DEFAULT_PATTERN}
        />
        {namePreview && (
          <span className="name-preview" title={namePreview}>
            {namePreview}{selectedImage ? `.${selectedImage.name.split(".").pop()}` : ""}
          </span>
        )}
      </div>

      <span className="spacer" />

      <button className="btn-success" onClick={handleSave} disabled={!canSave}>
        {saving ? "保存中..." : "保存全部"}
      </button>
    </div>
  );
}

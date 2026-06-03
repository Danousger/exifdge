import { useRef } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { readFile } from "@tauri-apps/plugin-fs";
import { invoke } from "@tauri-apps/api/core";
import { ImageFile, ExifEntry } from "../App";

interface Props {
  images: ImageFile[];
  setImages: (imgs: ImageFile[]) => void;
  selectedIndex: number;
  setSelectedIndex: (i: number) => void;
  outputFolder: string;
  setOutputFolder: (f: string) => void;
  showMsg: (m: string, err?: boolean) => void;
  saving: boolean;
  setSaving: (v: boolean) => void;
}

export default function Toolbar({
  images,
  setImages,
  selectedIndex,
  setSelectedIndex,
  outputFolder,
  setOutputFolder,
  showMsg,
  saving,
  setSaving,
}: Props) {
  const fileInputRef = useRef<HTMLInputElement>(null);

  // ── Import Images ──
  const handleImportImages = async () => {
    try {
      const selected = await open({
        multiple: true,
        filters: [{ name: "图片", extensions: ["tif", "tiff", "jpg", "jpeg", "png"] }],
      });

      if (!selected) return;

      const paths: string[] = Array.isArray(selected) ? selected : [selected];
      if (paths.length === 0) return;

      showMsg(`正在导入 ${paths.length} 张图片...`);

      const newImages: ImageFile[] = [];

      for (const path of paths) {
        const name = path.replace(/^.*[\\/]/, "");
        try {
          // Read file bytes and convert to base64
          const bytes = await readFile(path);
          const base64 = await invoke<string>("get_preview_base64", { path });

          // Read EXIF from file
          let exif: ExifEntry[];
          try {
            exif = await invoke<ExifEntry[]>("read_tiff_exif", { path });
          } catch {
            exif = [];
          }

          newImages.push({ name, path, base64, exif });
        } catch (e) {
          showMsg(`❌ 读取失败: ${name} — ${e}`, true);
        }
      }

      if (newImages.length > 0) {
        const updated = [...images, ...newImages];
        setImages(updated);
        if (selectedIndex < 0) setSelectedIndex(updated.length - newImages.length);
        showMsg(`✅ 成功导入 ${newImages.length} 张图片`);
      }
    } catch (e) {
      showMsg(`❌ 导入失败: ${e}`, true);
    }
  };

  // ── Import JSON ──
  const handleImportJson = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!selected) return;

      const path = selected as string;
      const bytes = await readFile(path);
      const text = new TextDecoder().decode(bytes);
      const data = JSON.parse(text);

      // Expect array of EXIF objects
      const entriesArray: Record<string, unknown>[] = Array.isArray(data) ? data : [data];
      showMsg(`📄 JSON 包含 ${entriesArray.length} 条 EXIF 记录`);

      if (images.length === 0) {
        showMsg("⚠️ 请先导入图片，再导入 JSON", true);
        return;
      }

      // Map JSON entries to images by index
      const updated = [...images];
      for (let i = 0; i < Math.min(entriesArray.length, updated.length); i++) {
        const jsonExif = entriesArray[i];
        const exifEntries: ExifEntry[] = [];

        for (const [tag, value] of Object.entries(jsonExif)) {
          if (tag === "SourceFile" || tag === "ImageNumber") continue;
          let displayValue = "";
          if (typeof value === "number") {
            displayValue = String(value);
          } else if (typeof value === "string") {
            displayValue = value;
          } else {
            displayValue = JSON.stringify(value);
          }
          exifEntries.push({ tag, value: displayValue });
        }

        updated[i] = { ...updated[i], exif: exifEntries };
      }
      setImages(updated);
      showMsg(`✅ 已应用 JSON EXIF 数据到前 ${Math.min(entriesArray.length, updated.length)} 张图片`);
    } catch (e) {
      showMsg(`❌ JSON 导入失败: ${e}`, true);
    }
  };

  // ── Select Output Folder ──
  const handleSelectOutput = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
      });
      if (selected) {
        setOutputFolder(selected as string);
        showMsg(`📁 输出目录: ${selected}`);
      }
    } catch (e) {
      showMsg(`❌ 选择文件夹失败: ${e}`, true);
    }
  };

  // ── Save Images ──
  const handleSave = async () => {
    if (images.length === 0) {
      showMsg("⚠️ 没有可保存的图片", true);
      return;
    }
    if (!outputFolder) {
      showMsg("⚠️ 请先选择输出目录", true);
      return;
    }

    setSaving(true);
    let saved = 0;
    let failed = 0;

    try {
      for (const img of images) {
        if (img.exif.length === 0) {
          showMsg(`⚠️ 跳过 "${img.name}"：没有 EXIF 数据`, true);
          continue;
        }

        const outName = img.name.replace(/\.(tif|tiff)$/i, "_exif.tif");
        const outPath = `${outputFolder}/${outName}`;

        try {
          await invoke("write_tiff_exif", {
            inputPath: img.path,
            outputPath: outPath,
            entries: img.exif,
          });
          saved++;
        } catch (e) {
          failed++;
          showMsg(`❌ 保存失败 "${img.name}": ${e}`, true);
        }
      }

      showMsg(`✅ 保存完成: ${saved} 成功` + (failed > 0 ? `, ${failed} 失败` : ""));
    } catch (e) {
      showMsg(`❌ 保存出错: ${e}`, true);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="toolbar">
      <input
        ref={fileInputRef}
        type="file"
        accept="image/*"
        multiple
        style={{ display: "none" }}
        onChange={() => {}}
      />

      <button className="btn-primary" onClick={handleImportImages}>
        🖼️ 导入图片
      </button>

      <button className="btn-secondary" onClick={handleImportJson}>
        📄 导入 JSON EXIF
      </button>

      <button className="btn-secondary" onClick={handleSelectOutput}>
        📁 选择输出目录
      </button>

      <div className="spacer" />

      {images.length > 0 && (
        <select
          value={selectedIndex}
          onChange={(e) => setSelectedIndex(Number(e.target.value))}
        >
          <option value={-1}>— 选择图片 —</option>
          {images.map((img, i) => (
            <option key={i} value={i}>
              {img.name} ({img.exif.length} 项EXIF)
            </option>
          ))}
        </select>
      )}

      <button
        className="btn-success"
        onClick={handleSave}
        disabled={saving || images.length === 0}
      >
        {saving ? "⏳ 保存中..." : "💾 保存全部"}
      </button>
    </div>
  );
}

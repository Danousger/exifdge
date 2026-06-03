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

export default function Toolbar({
  images, setImages, selectedIndex, setSelectedIndex,
  outputFolder, setOutputFolder, showMsg, saving, setSaving,
  onSortByName,
}: Props) {
  // ── Import Images ──
  const handleImportImages = async () => {
    try {
      const selected = await open({
        multiple: true,
        filters: [{ name: "Images", extensions: ["tif", "tiff", "jpg", "jpeg", "png"] }],
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      if (paths.length === 0) return;

      showMsg(`Loading ${paths.length} image(s)...`);
      const newImages: ImageFileWithMatch[] = [];

      for (const path of paths) {
        const name = path.replace(/^.*[\\/]/, "");
        try {
          // Try preview; TIFF returns dimensions as error "TIFF|WxH"
          let base64 = "";
          let dimensions = "";
          try {
            base64 = await invoke<string>("get_preview_base64", { path });
          } catch (previewErr) {
            const msg = String(previewErr);
            if (msg.startsWith("TIFF|")) {
              dimensions = msg.substring(5); // "8000x6000"
            }
          }

          let exif: ExifEntry[];
          try { exif = await invoke<ExifEntry[]>("read_image_exif", { path }); }
          catch { exif = []; }

          newImages.push({ name, path, base64, exif, jsonMatchIndex: -1, dimensions });
        } catch (e) {
          showMsg(`Error: failed to read ${name} - ${e}`, true);
        }
      }

      if (newImages.length > 0) {
        const updated = [...images, ...newImages];
        setImages(updated);
        if (selectedIndex < 0) setSelectedIndex(updated.length - newImages.length);
        showMsg(`Imported ${newImages.length} image(s)`);
      }
    } catch (e) { showMsg(`Error: import failed - ${e}`, true); }
  };

  // ── Import JSON ──
  const handleImportJson = async () => {
    try {
      const selected = await open({ multiple: false, filters: [{ name: "JSON", extensions: ["json"] }] });
      if (!selected) return;

      const data = await invoke<any>("read_json_file", { path: selected as string });
      const entriesArray: Record<string, unknown>[] = Array.isArray(data) ? data : [data];
      showMsg(`JSON contains ${entriesArray.length} EXIF record(s)`);

      if (images.length === 0) { showMsg("Load images first before importing JSON", true); return; }

      // Match by index: JSON[0] -> image[0], etc.
      const updated = images.map((img, i) => {
        if (i >= entriesArray.length) return img;
        const jsonExif = entriesArray[i];
        const exifEntries: ExifEntry[] = [];
        for (const [tag, value] of Object.entries(jsonExif)) {
          if (tag === "SourceFile" || tag === "ImageNumber") continue;
          exifEntries.push({ tag, value: typeof value === "number" ? String(value) : String(value) });
        }
        return { ...img, exif: exifEntries, jsonMatchIndex: i };
      });
      setImages(updated);
      showMsg(`Applied JSON to first ${Math.min(entriesArray.length, updated.length)} image(s) by index order`);
    } catch (e) { showMsg(`Error: JSON import failed - ${e}`, true); }
  };

  // ── Output Folder ──
  const handleSelectOutput = async () => {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (selected) { setOutputFolder(selected as string); showMsg(`Output: ${selected}`); }
    } catch (e) { showMsg(`Error: folder selection failed - ${e}`, true); }
  };

  // ── Save ──
  const handleSave = async () => {
    if (images.length === 0) { showMsg("No images to save", true); return; }
    if (!outputFolder) { showMsg("Select an output folder first", true); return; }

    setSaving(true);
    let saved = 0, failed = 0, skipped = 0;

    for (const img of images) {
      if (img.exif.length === 0) { skipped++; continue; }
      const outPath = `${outputFolder}/${img.name}`;
      try {
        await invoke("write_image_exif", { inputPath: img.path, outputPath: outPath, entries: img.exif });
        saved++;
      } catch (e) { failed++; showMsg(`Error: failed to save "${img.name}" - ${e}`, true); }
    }
    const parts = [`Saved: ${saved}`];
    if (failed > 0) parts.push(`Failed: ${failed}`);
    if (skipped > 0) parts.push(`Skipped (no EXIF): ${skipped}`);
    showMsg(parts.join("  |  "));
    setSaving(false);
  };

  const canSave = !saving && images.length > 0 && outputFolder.length > 0;

  return (
    <div className="toolbar">
      <button className="btn-primary" onClick={handleImportImages}>Import Images</button>
      <button className="btn-secondary" onClick={handleImportJson}>Import JSON</button>
      <button className="btn-secondary" onClick={onSortByName} disabled={images.length < 2} title="Sort A-Z by filename">Sort A-Z</button>

      <span className="tbl-sep" />

      <button className="btn-secondary" onClick={handleSelectOutput}>
        {outputFolder ? "Output Folder" : "Select Output Folder"}
      </button>
      {outputFolder && <span className="path-hint" title={outputFolder}>{outputFolder.replace(/^.*[\\/]/, "")}</span>}

      <span className="spacer" />

      <button className="btn-success" onClick={handleSave} disabled={!canSave}>
        {saving ? "Saving..." : "Save All"}
      </button>
    </div>
  );
}

import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import Toolbar from "./components/Toolbar";
import FileList from "./components/FileList";
import ImagePreview from "./components/ImagePreview";
import ExifTable from "./components/ExifTable";

export interface ExifEntry {
  tag: string;
  value: string;
}

export interface ImageFile {
  name: string;
  path: string;
  base64: string;
  exif: ExifEntry[];
}

/** Which JSON entry (by index in the JSON array) is assigned to this image, or -1 if none */
export interface ImageFileWithMatch extends ImageFile {
  jsonMatchIndex: number;
  dimensions: string;  // e.g. "8000x6000" or "" if unknown
}

function App() {
  const [images, setImages] = useState<ImageFileWithMatch[]>([]);
  const [selectedIndex, setSelectedIndex] = useState<number>(-1);
  const [outputFolder, setOutputFolder] = useState<string>("");
  const [message, setMessage] = useState<string>("");
  const [saving, setSaving] = useState<boolean>(false);

  // Split ratios: sidebar width, preview/exif split
  const [sidebarWidth, setSidebarWidth] = useState<number>(230);
  const [splitRatio, setSplitRatio] = useState<number>(55);

  const selectedImage = selectedIndex >= 0 ? images[selectedIndex] : null;

  // Lazy preview: only generate thumbnail on demand
  const handleLoadPreview = useCallback(async () => {
    if (!selectedImage || selectedImage.base64) return;
    try {
      const base64 = await invoke<string>("get_preview_base64", { path: selectedImage.path });
      setImages(prev => {
        const u = [...prev];
        u[selectedIndex] = { ...selectedImage, base64 };
        return u;
      });
    } catch (e) {
      const msg = String(e);
      const dims = msg.includes("|") ? msg.split("|")[1] : "";
      setImages(prev => {
        const u = [...prev];
        u[selectedIndex] = { ...selectedImage, dimensions: dims || msg };
        return u;
      });
    }
  }, [selectedImage, selectedIndex]);

  const showMsg = useCallback((msg: string, isError = false) => {
    setMessage(msg);
    if (!isError) setTimeout(() => setMessage(""), 3500);
  }, []);

  const handleExifChange = useCallback((index: number, field: "tag" | "value", newValue: string) => {
    if (!selectedImage) return;
    setImages(prev => {
      const u = [...prev];
      const newExif = [...selectedImage.exif];
      newExif[index] = { ...newExif[index], [field]: newValue };
      u[selectedIndex] = { ...selectedImage, exif: newExif };
      return u;
    });
  }, [selectedImage, selectedIndex]);

  const handleDeleteExifRow = useCallback((index: number) => {
    if (!selectedImage) return;
    setImages(prev => {
      const u = [...prev];
      u[selectedIndex] = { ...selectedImage, exif: selectedImage.exif.filter((_, i) => i !== index) };
      return u;
    });
  }, [selectedImage, selectedIndex]);

  const handleAddExifRow = useCallback(() => {
    if (!selectedImage) return;
    setImages(prev => {
      const u = [...prev];
      u[selectedIndex] = { ...selectedImage, exif: [...selectedImage.exif, { tag: "", value: "" }] };
      return u;
    });
  }, [selectedImage, selectedIndex]);

  const handleSortByName = useCallback(() => {
    setImages(prev => {
      const sorted = [...prev].sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
      return sorted;
    });
    setSelectedIndex(-1);
  }, []);

  return (
    <div className="app">
      <Toolbar
        images={images}
        setImages={setImages}
        selectedIndex={selectedIndex}
        setSelectedIndex={setSelectedIndex}
        outputFolder={outputFolder}
        setOutputFolder={setOutputFolder}
        showMsg={showMsg}
        saving={saving}
        setSaving={setSaving}
        onSortByName={handleSortByName}
      />

      {message && (
        <div className={`app-message ${message.includes("failed") || message.includes("error") || message.includes("Error") ? "msg-error" : "msg-info"}`}>
          {message}
        </div>
      )}

      <div className="main-content">
        <div className="sidebar" style={{ width: sidebarWidth }}>
          <FileList
            images={images}
            setImages={setImages}
            selectedIndex={selectedIndex}
            onSelect={setSelectedIndex}
          />
        </div>

        <div
          className="sidebar-resize-handle"
          onMouseDown={(e) => {
            e.preventDefault();
            const startX = e.clientX;
            const startW = sidebarWidth;
            const onMove = (ev: MouseEvent) => {
              const nw = Math.max(160, Math.min(400, startW + (ev.clientX - startX)));
              setSidebarWidth(nw);
            };
            const onUp = () => { document.removeEventListener("mousemove", onMove); document.removeEventListener("mouseup", onUp); };
            document.addEventListener("mousemove", onMove);
            document.addEventListener("mouseup", onUp);
          }}
        />

        <div className="editor-area">
          <div className="preview-pane" style={{ flex: `${splitRatio} 1 0%` }}>
            <ImagePreview image={selectedImage} onLoadPreview={handleLoadPreview} />
          </div>

          <div
            className="resize-handle"
            onMouseDown={(e) => {
              e.preventDefault();
              const editorEl = (e.target as HTMLElement).parentElement!;
              const startY = e.clientY;
              const startRatio = splitRatio;
              const onMove = (ev: MouseEvent) => {
                const dy = ev.clientY - startY;
                const h = editorEl.clientHeight;
                const newRatio = Math.max(20, Math.min(80, startRatio + (dy / h) * 100));
                setSplitRatio(newRatio);
              };
              const onUp = () => { document.removeEventListener("mousemove", onMove); document.removeEventListener("mouseup", onUp); };
              document.addEventListener("mousemove", onMove);
              document.addEventListener("mouseup", onUp);
            }}
          />

          <div className="exif-pane" style={{ flex: `${100 - splitRatio} 1 0%` }}>
            <ExifTable
              image={selectedImage}
              onEdit={handleExifChange}
              onDelete={handleDeleteExifRow}
              onAdd={handleAddExifRow}
            />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;

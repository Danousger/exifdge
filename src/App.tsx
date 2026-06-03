import { useState } from "react";
import Toolbar from "./components/Toolbar";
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

function App() {
  const [images, setImages] = useState<ImageFile[]>([]);
  const [selectedIndex, setSelectedIndex] = useState<number>(-1);
  const [outputFolder, setOutputFolder] = useState<string>("");
  const [message, setMessage] = useState<string>("");
  const [saving, setSaving] = useState<boolean>(false);

  const selectedImage = selectedIndex >= 0 ? images[selectedIndex] : null;

  const showMsg = (msg: string, isError = false) => {
    setMessage(msg);
    if (!isError) {
      setTimeout(() => setMessage(""), 3000);
    }
  };

  const handleExifChange = (index: number, field: "tag" | "value", newValue: string) => {
    if (!selectedImage) return;
    const updated = [...images];
    const newExif = [...selectedImage.exif];
    newExif[index] = { ...newExif[index], [field]: newValue };
    updated[selectedIndex] = { ...selectedImage, exif: newExif };
    setImages(updated);
  };

  const handleDeleteExifRow = (index: number) => {
    if (!selectedImage) return;
    const updated = [...images];
    const newExif = selectedImage.exif.filter((_, i) => i !== index);
    updated[selectedIndex] = { ...selectedImage, exif: newExif };
    setImages(updated);
  };

  const handleAddExifRow = () => {
    if (!selectedImage) return;
    const updated = [...images];
    updated[selectedIndex] = {
      ...selectedImage,
      exif: [...selectedImage.exif, { tag: "", value: "" }],
    };
    setImages(updated);
  };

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
      />

      {message && (
        <div className={`message ${message.includes("❌") || message.includes("失败") ? "error" : "success"}`}>
          {message}
        </div>
      )}

      <div className="main-content">
        <div className="left-panel">
          <ImagePreview image={selectedImage} />
        </div>
        <div className="right-panel">
          <ExifTable
            image={selectedImage}
            onEdit={handleExifChange}
            onDelete={handleDeleteExifRow}
            onAdd={handleAddExifRow}
          />
        </div>
      </div>
    </div>
  );
}

export default App;

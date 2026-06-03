import { ImageFileWithMatch } from "../App";

interface Props {
  images: ImageFileWithMatch[];
  setImages: (imgs: ImageFileWithMatch[]) => void;
  selectedIndex: number;
  onSelect: (i: number) => void;
  onMove: (index: number, dir: -1 | 1) => void;
}

export default function FileList({ images, setImages, selectedIndex, onSelect, onMove }: Props) {
  const handleRemove = (index: number) => {
    const updated = images.filter((_, i) => i !== index);
    setImages(updated);
    if (selectedIndex >= updated.length) onSelect(updated.length - 1);
    else if (selectedIndex === index) onSelect(-1);
  };

  return (
    <>
      <div className="sidebar-header">
        <span>Images ({images.length})</span>
      </div>
      <div className="file-list">
        {images.length === 0 && (
          <div style={{ padding: 16, color: "var(--text-dim)", fontSize: 12, textAlign: "center" }}>
            No images loaded
          </div>
        )}
        {images.map((img, i) => (
          <div
            key={`${img.name}-${i}`}
            className={`file-item ${i === selectedIndex ? "active" : ""}`}
            onClick={() => onSelect(i)}
          >
            <span className="file-icon">
              {img.name.toLowerCase().endsWith(".jpg") || img.name.toLowerCase().endsWith(".jpeg")
                ? "JPG" : img.name.toLowerCase().endsWith(".png") ? "PNG" : "TIF"}
            </span>
            <span className="file-name" title={img.name}>{img.name}</span>
            <span className={`file-badge ${img.exif.length > 0 ? "matched" : ""}`}>
              {img.exif.length > 0 ? `${img.exif.length}` : "0"}
            </span>
            <button className="move-btn" title="Move up" onClick={(e) => { e.stopPropagation(); onMove(i, -1); }} disabled={i === 0}>
              &#9650;
            </button>
            <button className="move-btn" title="Move down" onClick={(e) => { e.stopPropagation(); onMove(i, 1); }} disabled={i === images.length - 1}>
              &#9660;
            </button>
            <button className="remove-btn" title="Remove" onClick={(e) => { e.stopPropagation(); handleRemove(i); }}>
              x
            </button>
          </div>
        ))}
      </div>
    </>
  );
}

import { useState, useCallback } from "react";
import { ImageFileWithMatch } from "../App";

interface Props {
  images: ImageFileWithMatch[];
  setImages: React.Dispatch<React.SetStateAction<ImageFileWithMatch[]>>;
  selectedIndex: number;
  onSelect: (i: number) => void;
}

export default function FileList({ images, setImages, selectedIndex, onSelect }: Props) {
  const [dragIndex, setDragIndex] = useState<number | null>(null);
  const [dropTarget, setDropTarget] = useState<number | null>(null);

  const handleDragStart = useCallback((e: React.DragEvent, index: number) => {
    setDragIndex(index);
    e.dataTransfer.effectAllowed = "move";
    e.dataTransfer.setData("text/plain", String(index));
    // Make drag image semi-transparent
    const el = e.currentTarget as HTMLElement;
    requestAnimationFrame(() => { el.style.opacity = "0.4"; });
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent, index: number) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    setDropTarget(index);
  }, []);

  const handleDragLeave = useCallback(() => {
    setDropTarget(null);
  }, []);

  const handleDrop = useCallback((e: React.DragEvent, targetIndex: number) => {
    e.preventDefault();
    setDropTarget(null);
    if (dragIndex === null || dragIndex === targetIndex) return;

    setImages(prev => {
      const updated = [...prev];
      const [moved] = updated.splice(dragIndex, 1);
      updated.splice(targetIndex, 0, moved);
      return updated;
    });

    // Update selection to follow the moved item
    if (selectedIndex === dragIndex) {
      onSelect(targetIndex);
    } else if (selectedIndex >= targetIndex && selectedIndex < dragIndex) {
      onSelect(selectedIndex + 1);
    } else if (selectedIndex <= targetIndex && selectedIndex > dragIndex) {
      onSelect(selectedIndex - 1);
    }
  }, [dragIndex, selectedIndex, setImages, onSelect]);

  const handleDragEnd = useCallback((e: React.DragEvent) => {
    (e.currentTarget as HTMLElement).style.opacity = "1";
    setDragIndex(null);
    setDropTarget(null);
  }, []);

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
          <div className="file-list-empty">
            No images loaded
          </div>
        )}
        {images.map((img, i) => {
          const ext = img.name.split(".").pop()?.toLowerCase() || "";
          const fmt = ext === "jpg" || ext === "jpeg" ? "JPG"
                    : ext === "png" ? "PNG" : "TIF";
          const isActive = i === selectedIndex;
          const isDropBefore = dropTarget === i && dragIndex !== null && dragIndex > i;
          const isDropAfter = dropTarget === i && dragIndex !== null && dragIndex < i;

          return (
            <div key={`${img.name}-${i}`}>
              {isDropBefore && <div className="drop-indicator" />}
              <div
                className={`file-item${isActive ? " active" : ""}`}
                onDragOver={(e) => handleDragOver(e, i)}
                onDragLeave={handleDragLeave}
                onDrop={(e) => handleDrop(e, i)}
                onClick={() => onSelect(i)}
              >
                <span
                  className="drag-handle"
                  draggable={true}
                  onDragStart={(e) => handleDragStart(e, i)}
                  onDragEnd={handleDragEnd}
                  title="Drag to reorder"
                >::</span>
                <span className="file-icon">{fmt}</span>
                <span className="file-name" title={img.name}>{img.name}</span>
                <span className={`file-badge${img.exif.length > 0 ? " matched" : ""}`}>
                  {img.exif.length || "0"}
                </span>
                <button
                  className="remove-btn"
                  title="Remove"
                  onClick={(e) => { e.stopPropagation(); handleRemove(i); }}
                >x</button>
              </div>
              {isDropAfter && <div className="drop-indicator" />}
            </div>
          );
        })}
      </div>
    </>
  );
}

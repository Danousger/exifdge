import { useState, useRef, useCallback, useEffect } from "react";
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
  const listRef = useRef<HTMLDivElement>(null);
  const itemRects = useRef<{ top: number; bottom: number }[]>([]);

  const refreshRects = useCallback(() => {
    if (!listRef.current) return;
    const items = listRef.current.querySelectorAll(".file-item");
    itemRects.current = Array.from(items).map(el => {
      const r = el.getBoundingClientRect();
      return { top: r.top, bottom: r.bottom };
    });
  }, []);

  useEffect(() => { refreshRects(); }, [images, refreshRects]);

  const getDropTarget = useCallback((clientY: number): number | null => {
    for (let i = 0; i < itemRects.current.length; i++) {
      const { top, bottom } = itemRects.current[i];
      if (clientY >= top && clientY <= bottom) return i;
    }
    if (itemRects.current.length > 0 && clientY > itemRects.current[itemRects.current.length - 1].bottom) {
      return itemRects.current.length;
    }
    return null;
  }, []);

  const handlePointerDown = useCallback((e: React.PointerEvent, index: number) => {
    e.preventDefault(); e.stopPropagation();
    (e.target as HTMLElement).setPointerCapture(e.pointerId);
    setDragIndex(index); refreshRects();
  }, [refreshRects]);

  const handlePointerMove = useCallback((e: React.PointerEvent) => {
    if (dragIndex === null) return;
    const target = getDropTarget(e.clientY);
    setDropTarget(target !== null && target !== dragIndex ? target : null);
  }, [dragIndex, getDropTarget]);

  const handlePointerUp = useCallback((e: React.PointerEvent) => {
    if (dragIndex === null) return;
    (e.target as HTMLElement).releasePointerCapture(e.pointerId);
    const target = getDropTarget(e.clientY);
    if (target !== null && target !== dragIndex && target !== dragIndex + 1) {
      setImages(prev => {
        const updated = [...prev];
        const [moved] = updated.splice(dragIndex, 1);
        const insertAt = target > dragIndex ? target - 1 : target;
        updated.splice(insertAt, 0, moved);
        return updated;
      });
      if (selectedIndex === dragIndex) {
        const insertAt = target > dragIndex ? target - 1 : target;
        onSelect(insertAt);
      }
    }
    setDragIndex(null); setDropTarget(null);
  }, [dragIndex, getDropTarget, setImages, selectedIndex, onSelect]);

  const handleRemove = (index: number) => {
    const updated = images.filter((_, i) => i !== index);
    setImages(updated);
    if (selectedIndex >= updated.length) onSelect(updated.length - 1);
    else if (selectedIndex === index) onSelect(-1);
  };

  return (
    <>
      <div className="sidebar-header">
        <span>图片列表 ({images.length})</span>
      </div>
      <div className="file-list" ref={listRef}>
        {images.length === 0 && (
          <div className="file-list-empty">暂无图片</div>
        )}
        {images.map((img, i) => {
          const ext = img.name.split(".").pop()?.toLowerCase() || "";
          const fmt = ext === "jpg" || ext === "jpeg" ? "JPG"
                    : ext === "png" ? "PNG" : "TIF";
          const isActive = i === selectedIndex;
          const isDragging = dragIndex === i;
          const isDropBefore = dropTarget === i;

          return (
            <div key={`${img.name}-${i}`}>
              {isDropBefore && <div className="drop-indicator" />}
              <div
                className={`file-item${isActive ? " active" : ""}${isDragging ? " dragging" : ""}`}
                onClick={() => onSelect(i)}
                style={isDragging ? { opacity: 0.5 } : undefined}
              >
                <span className="drag-handle"
                  onPointerDown={(e) => handlePointerDown(e, i)}
                  onPointerMove={handlePointerMove}
                  onPointerUp={handlePointerUp}
                  title="拖拽排序"
                />
                <span className="file-idx">{i + 1}</span>
                <span className="file-icon">{fmt}</span>
                <span className="file-name" title={img.name}>{img.name}</span>
                <span className={`file-badge${img.exif.length > 0 ? " matched" : ""}`}>
                  {img.exif.length || "0"}
                </span>
                <button className="remove-btn" title="移除"
                  onClick={(e) => { e.stopPropagation(); handleRemove(i); }}
                >x</button>
              </div>
              {(dropTarget === i && dragIndex !== null && dragIndex < i) && <div className="drop-indicator" />}
            </div>
          );
        })}
      </div>
      <div className="sidebar-footer">
        Powered by ksuhi
      </div>
    </>
  );
}

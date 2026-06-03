import { useState } from "react";
import { ImageFileWithMatch } from "../App";

interface Props {
  image: ImageFileWithMatch | null;
  onLoadPreview: () => Promise<void>;
}

export default function ImagePreview({ image, onLoadPreview }: Props) {
  const [loading, setLoading] = useState(false);

  if (!image) {
    return (
      <div className="preview-placeholder">
        <p>从左侧列表选择图片</p>
      </div>
    );
  }

  if (image.base64) {
    return <img src={`data:image/png;base64,${image.base64}`} alt={image.name} />;
  }

  const handleLoad = async () => {
    setLoading(true);
    try { await onLoadPreview(); }
    finally { setLoading(false); }
  };

  return (
    <div className="preview-placeholder">
      <p style={{ fontWeight: 600 }}>{image.name}</p>
      {image.dimensions && <p style={{ marginTop: 4, color: "var(--text-dim)" }}>{image.dimensions} px</p>}
      <button
        onClick={handleLoad}
        disabled={loading}
        style={{
          marginTop: 12, padding: "8px 20px", border: "none", borderRadius: 6,
          background: "var(--btn-primary)", color: "#fff", cursor: "pointer",
          fontSize: 14, fontFamily: "inherit",
        }}
      >
        {loading ? "加载中..." : "加载预览"}
      </button>
    </div>
  );
}

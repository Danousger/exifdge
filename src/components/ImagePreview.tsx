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
      <button className="btn-primary" onClick={handleLoad} disabled={loading}
        style={{ marginTop: 14 }}
      >
        {loading ? "Loading..." : "加载预览"}
      </button>
    </div>
  );
}

import { useState } from "react";
import { ImageFileWithMatch } from "../App";
import { LOGO_B64 } from "../logoBase64";

interface Props {
  image: ImageFileWithMatch | null;
  onLoadPreview: () => Promise<void>;
}

export default function ImagePreview({ image, onLoadPreview }: Props) {
  const [loading, setLoading] = useState(false);

  const handleLoad = async () => {
    setLoading(true);
    try { await onLoadPreview(); }
    finally { setLoading(false); }
  };

  // ── No image selected: full logo watermark ──
  if (!image) {
    return (
      <div className="preview-watermark">
        <img src={`data:image/png;base64,${LOGO_B64}`} alt="" className="watermark-logo" />
        <p className="watermark-text">从左侧列表选择图片预览</p>
      </div>
    );
  }

  // ── Preview loaded: show image ──
  if (image.base64) {
    return (
      <div className="preview-container">
        <img className="preview-logo-badge" src={`data:image/png;base64,${LOGO_B64}`} alt="" />
        <img src={`data:image/png;base64,${image.base64}`} alt={image.name} className="preview-main" />
      </div>
    );
  }

  // ── Image selected, no preview yet ──
  return (
    <div className="preview-watermark">
      <img src={`data:image/png;base64,${LOGO_B64}`} alt="" className="watermark-logo watermark-dim" />
      <div className="preview-info">
        <p className="preview-filename">{image.name}</p>
        {image.dimensions && <p className="preview-dims">{image.dimensions} px</p>}
        <button
          className="preview-load-btn"
          onClick={handleLoad}
          disabled={loading}
        >
          {loading ? (
            <span className="loading-spinner" />
          ) : (
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <rect x="3" y="3" width="18" height="18" rx="2" ry="2"/>
              <circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/>
            </svg>
          )}
          {loading ? "加载中..." : "加载预览"}
        </button>
      </div>
    </div>
  );
}

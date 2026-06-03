import { ImageFileWithMatch } from "../App";

interface Props { image: ImageFileWithMatch | null }

export default function ImagePreview({ image }: Props) {
  if (!image) {
    return (
      <div className="preview-placeholder">
        <p>Select an image from the file list to preview</p>
      </div>
    );
  }

  if (!image.base64) {
    return (
      <div className="preview-placeholder">
        <p style={{ fontWeight: 600 }}>{image.name}</p>
        {image.dimensions && <p style={{ marginTop: 4, fontSize: 13 }}>{image.dimensions} px</p>}
        <p style={{ marginTop: 8, fontSize: 11, color: "var(--text-dim)" }}>
          Preview disabled for large TIFF files to conserve memory
        </p>
      </div>
    );
  }

  return (
    <img
      src={`data:image/png;base64,${image.base64}`}
      alt={image.name}
    />
  );
}

import { ImageFileWithMatch } from "../App";

interface Props { image: ImageFileWithMatch | null }

export default function ImagePreview({ image }: Props) {
  if (!image) {
    return (
      <div className="preview-placeholder">
        <p>Select an image from the file list to preview</p>
        <p style={{ marginTop: 8, fontSize: 11, color: "var(--text-dim)" }}>
          Supports TIFF, JPEG, PNG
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

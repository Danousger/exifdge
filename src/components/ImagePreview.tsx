import { ImageFile } from "../App";

interface Props {
  image: ImageFile | null;
}

export default function ImagePreview({ image }: Props) {
  if (!image) {
    return (
      <div className="preview-placeholder">
        📷 请导入图片以预览
        <br />
        <small>支持 TIFF / JPEG 格式</small>
      </div>
    );
  }

  return (
    <img
      className="preview-image"
      src={`data:image/tiff;base64,${image.base64}`}
      alt={image.name}
    />
  );
}

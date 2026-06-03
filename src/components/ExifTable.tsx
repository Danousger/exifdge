import { ImageFile, ExifEntry } from "../App";

interface Props {
  image: ImageFile | null;
  onEdit: (index: number, field: "tag" | "value", val: string) => void;
  onDelete: (index: number) => void;
  onAdd: () => void;
}

export default function ExifTable({ image, onEdit, onDelete, onAdd }: Props) {
  if (!image) {
    return (
      <>
        <h3>📋 EXIF 数据</h3>
        <div className="table-scroll" style={{ padding: 20, color: "var(--text-dim)", fontSize: 13 }}>
          请先导入图片
        </div>
      </>
    );
  }

  if (image.exif.length === 0) {
    return (
      <>
        <h3>📋 EXIF 数据 — {image.name}</h3>
        <div className="table-scroll" style={{ padding: 20, color: "var(--text-dim)", fontSize: 13 }}>
          该图片没有 EXIF 数据。请导入 JSON 或手动添加。
        </div>
        <div className="table-actions">
          <button onClick={onAdd}>＋ 添加行</button>
        </div>
      </>
    );
  }

  return (
    <>
      <h3>📋 EXIF 数据 — {image.name}（{image.exif.length} 项）</h3>
      <div className="table-scroll">
        <table className="exif-table">
          <thead>
            <tr>
              <th style={{ width: "35%" }}>标签</th>
              <th style={{ width: "50%" }}>值</th>
              <th style={{ width: "15%" }}>操作</th>
            </tr>
          </thead>
          <tbody>
            {image.exif.map((entry: ExifEntry, i: number) => (
              <tr key={i}>
                <td>
                  <input
                    type="text"
                    value={entry.tag}
                    onChange={(e) => onEdit(i, "tag", e.target.value)}
                    placeholder="标签名"
                  />
                </td>
                <td>
                  <input
                    type="text"
                    value={entry.value}
                    onChange={(e) => onEdit(i, "value", e.target.value)}
                    placeholder="值"
                  />
                </td>
                <td>
                  <button className="del-btn" onClick={() => onDelete(i)}>
                    ✕
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="table-actions">
        <button onClick={onAdd}>＋ 添加行</button>
      </div>
    </>
  );
}

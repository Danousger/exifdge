import { ImageFileWithMatch, ExifEntry } from "../App";

interface Props {
  image: ImageFileWithMatch | null;
  onEdit: (index: number, field: "tag" | "value", val: string) => void;
  onDelete: (index: number) => void;
  onAdd: () => void;
}

export default function ExifTable({ image, onEdit, onDelete, onAdd }: Props) {
  if (!image) {
    return (
      <>
        <h3>EXIF 数据</h3>
        <div className="exif-empty">
          选择一张图片以查看或编辑其 EXIF 元数据
        </div>
      </>
    );
  }

  if (image.exif.length === 0) {
    return (
      <>
        <h3>EXIF 数据 &mdash; {image.name}</h3>
        <div className="exif-empty">
          此图片暂无 EXIF 数据，请导入 JSON 或手动添加标签。
        </div>
        <div className="table-footer">
          <button onClick={onAdd}>+ 添加标签</button>
        </div>
      </>
    );
  }

  return (
    <>
      <h3>EXIF 数据 &mdash; {image.name} ({image.exif.length} 项)</h3>
      <div className="table-scroll">
        <table className="exif-table">
          <thead>
            <tr>
              <th className="col-tag">标签</th>
              <th className="col-val">值</th>
              <th className="col-act"></th>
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
                <td style={{ textAlign: "center" }}>
                  <button className="row-action" onClick={() => onDelete(i)} title="删除">x</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="table-footer">
        <button onClick={onAdd}>+ 添加标签</button>
      </div>
    </>
  );
}

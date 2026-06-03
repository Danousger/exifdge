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
        <h3>EXIF Data</h3>
        <div className="exif-empty">Select an image to view or edit its EXIF metadata</div>
      </>
    );
  }

  if (image.exif.length === 0) {
    return (
      <>
        <h3>EXIF Data &mdash; {image.name}</h3>
        <div className="exif-empty">
          No EXIF data for this image. Import a JSON file or add tags manually.
        </div>
        <div className="table-footer">
          <button onClick={onAdd}>+ Add Tag</button>
        </div>
      </>
    );
  }

  return (
    <>
      <h3>EXIF Data &mdash; {image.name} ({image.exif.length} tags)</h3>
      <div className="table-scroll">
        <table className="exif-table">
          <thead>
            <tr>
              <th className="col-tag">Tag</th>
              <th className="col-val">Value</th>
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
                    placeholder="Tag name"
                  />
                </td>
                <td>
                  <input
                    type="text"
                    value={entry.value}
                    onChange={(e) => onEdit(i, "value", e.target.value)}
                    placeholder="Value"
                  />
                </td>
                <td style={{ textAlign: "center" }}>
                  <button className="row-action" onClick={() => onDelete(i)} title="Remove tag">x</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="table-footer">
        <button onClick={onAdd}>+ Add Tag</button>
      </div>
    </>
  );
}

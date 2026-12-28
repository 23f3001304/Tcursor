import { useModel } from "../../hooks/models/models";
import { ModelRow } from "../../shell/settings/models/ModelRow";

// What the models would add, and the button that downloads them. Nothing once they are there.
export function FetchNote() {
  const line = useModel("finding");
  if (!line || line.state === "ready") return null;
  return (
    <>
      <p>
        Boxes, cards and buttons work now. To cut out people and things of any shape, TCursor needs models
        that you download once. They run on this computer.
      </p>
      <ModelRow of="finding" />
    </>
  );
}

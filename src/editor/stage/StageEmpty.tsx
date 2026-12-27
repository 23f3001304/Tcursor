import { SunriseMark } from "../../shared/brand/SunriseMark";

export function StageEmpty() {
  return (
    <div className="e-stage-empty" role="status">
      <SunriseMark size={128} scene="opening" />
      <span>Preparing the preview</span>
    </div>
  );
}

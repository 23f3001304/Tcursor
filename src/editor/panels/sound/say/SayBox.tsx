import { paragraphs } from "../../../../shared/sound/speech";
import { Btn, Item } from "../../../controls/Controls";
import { complain, sayAll, stopSaying, useSaying, useSpeakers, write } from "../../../hooks/make/saying";
import type { ShellProps } from "../../../shell/shellProps";
import { speechOp } from "../../../timeline/model/speech";
import { Doing } from "../../captions/Doing";
import type { Trials } from "../useTrial";
import { HowFields } from "./HowFields";
import { VoiceList } from "./VoiceList";

export const WINDOWS = "Windows";

export function SayBox({ p, trials }: { p: ShellProps; trials: Trials }) {
  const { who, error: silent } = useSpeakers();
  const { next, now, error } = useSaying();
  const wrong = error || silent;
  const own = who?.voices.find((v) => v.name === next.voice);
  const voice = own ?? who?.voices.find((v) => v.name === who.usual);
  const many = paragraphs(next.say).length;
  const say = async () => {
    trials.stop();
    const of = { ...next, voice: own?.name, how: voice?.told ? next.how : undefined };
    const said = await sayAll(p.folder, of);
    const op = said.length > 0 && speechOp(said, p.timeMsRef.current, p.edits.blocks(), p.map);
    if (!op) return;
    const ids = await p.edits.addRun(op);
    if (ids.length) write({ say: "" });
    else complain("The video ends before that. Put the playhead earlier, or add an empty scene at the end.");
  };
  return (
    <Item>
      <textarea
        className="e-input"
        aria-label="What to say"
        rows={4}
        placeholder="Write what you want to hear. Each paragraph becomes a block of its own."
        spellCheck
        value={next.say}
        onChange={(e) => write({ say: e.target.value })}
        onKeyDown={(e) => e.stopPropagation()}
      />
      {who && (
        <>
          <VoiceList
            voices={who.voices}
            value={voice?.name ?? ""}
            onChange={(voice) => write({ voice })}
            trials={trials}
          />
          <HowFields of={next} told={!!voice?.told} onChange={write} />
        </>
      )}
      {now ? (
        <>
          <Doing label={now.line} pct={now.part * 100} />
          <Btn kind="soft" onClick={() => void stopSaying()}>
            Stop
          </Btn>
        </>
      ) : (
        <Btn kind="solid" disabled={!many || !who} onClick={() => void say()}>
          Say it at the playhead
        </Btn>
      )}
      {wrong && (
        <p className="e-err" role="alert">
          {wrong}
        </p>
      )}
      {(!who || who.by === WINDOWS) && (
        <>
          <p>These are the voices of Windows. There are better ones, which sound like somebody telling it.</p>
          <Btn kind="soft" onClick={p.openVoices}>
            See the other voices
          </Btn>
        </>
      )}
    </Item>
  );
}

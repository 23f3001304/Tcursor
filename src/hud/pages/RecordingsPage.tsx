import { useEffect, useState } from "react";
import { IconFolderOpen, IconMovie, IconPlus } from "@tabler/icons-react";
import { Btn } from "../../editor/controls/Controls";
import { fileSrc, listRecentProjects, type RecentProject } from "../../shared/ipc";
import { wordsOf } from "./takes";
import type { Opener } from "./useOpener";
import "./pages.css";

function Poster({ path }: { path: string | null | undefined }) {
  const [bad, setBad] = useState(false);
  return (
    <span className="h-poster">
      {path && !bad ? (
        <img src={fileSrc(path)} alt="" draggable={false} onError={() => setBad(true)} />
      ) : (
        <IconMovie size={20} stroke={1.6} aria-hidden />
      )}
    </span>
  );
}

export function RecordingsPage({ opener }: { opener: Opener }) {
  const [takes, setTakes] = useState<RecentProject[] | null>(null);
  const [opening, setOpening] = useState(false);
  useEffect(() => {
    let live = true;
    listRecentProjects()
      .then((all) => live && setTakes(all))
      .catch(() => live && setTakes([]));
    return () => {
      live = false;
    };
  }, []);
  const doing = (work: () => Promise<void>) => {
    if (opening) return;
    setOpening(true);
    void work().finally(() => setOpening(false));
  };
  return (
    <>
      <div className="e-roll h-takes">
        {takes?.map((t) => {
          const { title, note } = wordsOf(t);
          return (
            <button
              key={t.folder}
              type="button"
              className="h-take"
              title={t.folder}
              disabled={opening}
              onClick={() => doing(() => opener.open(t.folder))}
            >
              <Poster path={t.poster} />
              <span className="h-words">
                <b>{title}</b>
                {note && <small>{note}</small>}
              </span>
            </button>
          );
        })}
        {takes?.length === 0 && (
          <div className="h-empty">
            <IconMovie size={32} stroke={1.4} aria-hidden />
            <b>No recordings yet</b>
            <p>Record something, or begin a film without a recording. You can open both again from here.</p>
          </div>
        )}
      </div>
      <footer className="h-foot">
        <Btn
          kind="soft"
          icon={<IconPlus size={18} stroke={1.8} />}
          disabled={opening}
          onClick={() => doing(opener.begin)}
        >
          New film
        </Btn>
        <Btn
          kind="soft"
          icon={<IconFolderOpen size={18} stroke={1.8} />}
          disabled={opening}
          onClick={() => doing(opener.browse)}
        >
          Open another…
        </Btn>
      </footer>
    </>
  );
}

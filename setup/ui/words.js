// What the first screen says for each state of this computer, as Rust reports it. `line` and `note`
// get what setup_info answered. The main button either puts this version there or opens what is.
const LICENSE = 'By installing you agree to the <a href="#" data-do="license">license</a>.';

const FIRST = {
  new: {
    title: "Record your screen.<br />It comes out finished.",
    line: () => "",
    main: "Install",
    note: () => LICENSE,
  },
  older: {
    title: "Update<br />TCursor?",
    line: (i) => `You have ${i.installed || "an older version"}. This is ${i.version}.`,
    main: "Update",
    note: () => LICENSE,
  },
  same: {
    title: "TCursor is<br />already here.",
    line: (i) => `You have ${i.installed}, the version in this setup.`,
    main: "Open TCursor",
    opens: true,
    note: () => 'Not working right? <a href="#" data-do="install">Repair</a>',
  },
  newer: {
    title: "Yours is<br />newer.",
    line: (i) => `You have ${i.installed}. This setup has ${i.version}.`,
    main: "Open TCursor",
    opens: true,
    note: (i) => `<a href="#" data-do="install">Go back to ${i.version}</a>`,
  },
  broken: {
    title: "TCursor is<br />damaged.",
    line: () => "The program itself is missing. Repair puts it back.",
    main: "Repair",
    note: () => LICENSE,
  },
};

const DONE = {
  new: () => "TCursor is ready.",
  older: (i) => `TCursor ${i.version}<br />is ready.`,
  same: () => "TCursor is<br />repaired.",
  newer: (i) => `TCursor ${i.version}<br />is back.`,
  broken: () => "TCursor is<br />repaired.",
};

const STILL_OPEN = {
  title: "TCursor is<br />still open.",
  line: "Finish what you are doing there and close it. Then try again.",
};
const STOPPED = { install: "The install<br />stopped.", remove: "TCursor could not<br />be removed.", open: "TCursor would<br />not open." };
const GONE = { title: "TCursor is<br />uninstalled.", line: "Your recordings are still in Videos\\TCursor." };
const ABSENT = { title: "TCursor is not<br />on this computer.", line: "" };

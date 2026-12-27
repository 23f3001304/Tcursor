const WORDS = '.e-item [data-name="Words"] textarea, .e-item textarea';

export function focusWords(): void {
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      const box = document.querySelector<HTMLTextAreaElement>(WORDS);
      box?.focus();
      box?.select();
    }),
  );
}

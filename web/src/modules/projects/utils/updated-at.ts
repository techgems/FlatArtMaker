const pad = (n: number): string => String(n).padStart(2, '0');

/** A card's date: `YYYY-MM-DD HH:MM`, in local time. */
export function updatedAt(time: number): string {
  const d = new Date(time);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

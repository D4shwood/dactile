/// A path's last name; Windows writes its folders with `\`, and has no
/// other use for one, while a name on Linux may have it.
export function fileName(path: string): string {
  const windows = /^([A-Za-z]:|\\\\)/.test(path);
  return path.split(windows ? /[\\/]/ : "/").pop() || path;
}

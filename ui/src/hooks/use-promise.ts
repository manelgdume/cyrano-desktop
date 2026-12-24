import { useEffect, useState } from "react";

type Settled<T> = { data?: T; error?: unknown };

/** What a promise gives, or a value that is there already. */
export function usePromise<T>(source: T | Promise<T>): Settled<T> {
  const [settled, setSettled] = useState<Settled<T>>(() =>
    source instanceof Promise ? {} : { data: source },
  );
  useEffect(() => {
    if (!(source instanceof Promise)) return setSettled({ data: source });
    let live = true;
    source.then(
      (data) => live && setSettled({ data }),
      (error: unknown) => live && setSettled({ error }),
    );
    return () => void (live = false);
  }, [source]);
  return settled;
}

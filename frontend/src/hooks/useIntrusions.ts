import { useEffect, useState } from "react";
import { collection, limit, onSnapshot, orderBy, query } from "firebase/firestore";
import { db } from "../lib/firebase";
import type { IntrusionEvent } from "../types/domain";

export function useIntrusions(enabled: boolean, maxItems = 100) {
  const [intrusions, setIntrusions] = useState<IntrusionEvent[]>([]);
  const [loading, setLoading] = useState(enabled);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled) {
      setLoading(false);
      return;
    }
    const q = query(
      collection(db, "intrusion_logs"),
      orderBy("timestamp", "desc"),
      limit(maxItems),
    );
    const unsubscribe = onSnapshot(
      q,
      (snapshot) => {
        const rows = snapshot.docs.map((d) => d.data() as IntrusionEvent);
        setIntrusions(rows);
        setLoading(false);
        setError(null);
      },
      (err) => {
        setError(err.message);
        setLoading(false);
      },
    );
    return unsubscribe;
  }, [enabled, maxItems]);

  return { intrusions, loading, error };
}

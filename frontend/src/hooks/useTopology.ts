import { useEffect, useState } from "react";
import { doc, onSnapshot } from "firebase/firestore";
import { db } from "../lib/firebase";
import type { TopologySnapshot } from "../types/domain";

export function useTopology(enabled: boolean) {
  const [topology, setTopology] = useState<TopologySnapshot | null>(null);
  const [loading, setLoading] = useState(enabled);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled) {
      setLoading(false);
      return;
    }
    const ref = doc(db, "topology", "current");
    const unsubscribe = onSnapshot(
      ref,
      (snapshot) => {
        if (snapshot.exists()) {
          setTopology(snapshot.data() as TopologySnapshot);
        } else {
          setTopology(null);
        }
        setLoading(false);
        setError(null);
      },
      (err) => {
        setError(err.message);
        setLoading(false);
      },
    );
    return unsubscribe;
  }, [enabled]);

  return { topology, setTopology, loading, error };
}

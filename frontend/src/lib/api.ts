import type {
  DecoyTask,
  DecoyTemplate,
  IngestScanResponse,
  TopologySnapshot,
} from "../types/domain";

const API_BASE = (import.meta.env.VITE_API_BASE_URL ?? "").replace(/\/$/, "");

function apiUrl(path: string): string {
  return `${API_BASE}${path}`;
}

async function parseError(response: Response): Promise<string> {
  try {
    const body = (await response.json()) as { error?: string };
    return body.error ?? `Request failed (${response.status})`;
  } catch {
    return `Request failed (${response.status})`;
  }
}

export async function fetchTopology(): Promise<TopologySnapshot | null> {
  const response = await fetch(apiUrl("/api/topology"));
  if (response.status === 404) {
    return null;
  }
  if (!response.ok) {
    throw new Error(await parseError(response));
  }
  return (await response.json()) as TopologySnapshot;
}

export async function fetchDecoys(): Promise<DecoyTask[]> {
  const response = await fetch(apiUrl("/api/decoys"));
  if (!response.ok) {
    throw new Error(await parseError(response));
  }
  return (await response.json()) as DecoyTask[];
}

export async function uploadScanXml(xmlContent: string): Promise<IngestScanResponse> {
  const response = await fetch(apiUrl("/api/scans"), {
    method: "POST",
    headers: {
      "Content-Type": "application/xml",
    },
    body: xmlContent,
  });

  if (!response.ok) {
    throw new Error(await parseError(response));
  }

  return (await response.json()) as IngestScanResponse;
}

export async function deployDecoy(
  template: DecoyTemplate,
  targetChokeNodeId: string,
  bindPort?: number,
): Promise<DecoyTask> {
  const response = await fetch(apiUrl("/api/decoys"), {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      template,
      targetChokeNodeId,
      bindPort,
    }),
  });

  if (!response.ok) {
    throw new Error(await parseError(response));
  }

  return (await response.json()) as DecoyTask;
}

export async function teardownDecoy(decoyId: string): Promise<DecoyTask> {
  const response = await fetch(apiUrl(`/api/decoys/${encodeURIComponent(decoyId)}/teardown`), {
    method: "POST",
  });

  if (!response.ok) {
    throw new Error(await parseError(response));
  }

  return (await response.json()) as DecoyTask;
}

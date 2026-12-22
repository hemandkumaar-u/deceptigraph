export type NodeRole = "perimeter" | "workstation" | "jump_host" | "crown_jewel";

export type EdgeRelation =
  | "CAN_REACH"
  | "EXPLOITABLE_VIA"
  | "HAS_ADMIN_ON"
  | "STORES_CREDS_FOR";

export type DecoyTemplate = "ssh_cowrie" | "mock_admin_api" | "fake_postgres";

export type DecoyStatus = "PENDING_DEPLOY" | "ACTIVE" | "FAILED" | "TORN_DOWN";

export type Severity = "low" | "medium" | "high" | "critical";

export interface TopologyNode {
  id: string;
  ip: string;
  hostname: string;
  role: NodeRole;
  openPorts: number[];
  maxCvss: number;
  criticality: number;
}

export interface TopologyEdge {
  id: string;
  source: string;
  target: string;
  relation: EdgeRelation;
  protocol: string;
  riskScore: number;
  isCriticalPath: boolean;
}

export interface CriticalPath {
  pathId: string;
  nodeIds: string[];
  aggregateRisk: number;
}

export interface TopologySnapshot {
  updatedAt: string;
  nodes: TopologyNode[];
  edges: TopologyEdge[];
  criticalPaths: CriticalPath[];
}

export interface DecoyTask {
  decoyId: string;
  template: DecoyTemplate;
  targetChokeNodeId: string;
  bindHost: string;
  bindPort: number;
  status: DecoyStatus;
  containerId: string | null;
  createdAt: string;
}

export interface IntrusionEvent {
  eventId: string;
  decoyId: string;
  attackerIp: string;
  protocol: string;
  credentialsTried: string[];
  payload: string;
  severity: Severity;
  timestamp: string;
}

export interface ScanRecord {
  scanId: string;
  nodeCount: number;
  edgeCount: number;
  criticalPathCount: number;
  dispatchedDecoys: number;
  ingestedAt: string;
}

export interface IngestScanResponse {
  scan: ScanRecord;
  topology: TopologySnapshot;
  decoys: DecoyTask[];
}

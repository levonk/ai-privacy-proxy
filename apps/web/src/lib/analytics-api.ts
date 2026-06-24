interface AnalyticsStats {
  totalDetections: number;
  totalTransformations: number;
  avgConfidence: number;
  avgLatency: number;
}

interface DetectionData {
  timestamp: string;
  count: number;
}

interface TransformData {
  mode: string;
  count: number;
}

interface PerformanceData {
  timestamp: string;
  latency: number;
  throughput: number;
}

interface PIIBreakdownData {
  type: string;
  count: number;
  percentage: number;
}

interface ConfidenceData {
  range: string;
  count: number;
  percentage: number;
}

interface ComplianceMetrics {
  overallScore: number;
  gdprCompliant: boolean;
  hipaaCompliant: boolean;
  pciDssCompliant: boolean;
}

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

export async function getAnalyticsStats(timeRange: string): Promise<AnalyticsStats> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/stats?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch stats');
    return await response.json();
  } catch (error) {
    console.error('Analytics stats error:', error);
    return {
      totalDetections: 0,
      totalTransformations: 0,
      avgConfidence: 0,
      avgLatency: 0,
    };
  }
}

export async function getDetectionData(timeRange: string): Promise<DetectionData[]> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/detection?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch detection data');
    return await response.json();
  } catch (error) {
    console.error('Detection data error:', error);
    return [];
  }
}

export async function getTransformData(timeRange: string): Promise<TransformData[]> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/transformation?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch transformation data');
    return await response.json();
  } catch (error) {
    console.error('Transformation data error:', error);
    return [];
  }
}

export async function getPerformanceData(timeRange: string): Promise<PerformanceData[]> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/performance?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch performance data');
    return await response.json();
  } catch (error) {
    console.error('Performance data error:', error);
    return [];
  }
}

export async function getPIIBreakdown(timeRange: string): Promise<PIIBreakdownData[]> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/pii-breakdown?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch PII breakdown');
    return await response.json();
  } catch (error) {
    console.error('PII breakdown error:', error);
    return [];
  }
}

export async function getConfidenceDistribution(timeRange: string): Promise<ConfidenceData[]> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/confidence?range=${timeRange}`);
    if (!response.ok) throw new Error('Failed to fetch confidence distribution');
    return await response.json();
  } catch (error) {
    console.error('Confidence distribution error:', error);
    return [];
  }
}

export async function getComplianceMetrics(): Promise<ComplianceMetrics> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/analytics/compliance`);
    if (!response.ok) throw new Error('Failed to fetch compliance metrics');
    return await response.json();
  } catch (error) {
    console.error('Compliance metrics error:', error);
    return {
      overallScore: 0,
      gdprCompliant: false,
      hipaaCompliant: false,
      pciDssCompliant: false,
    };
  }
}

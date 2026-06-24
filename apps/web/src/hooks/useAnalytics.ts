'use client';

import { useState, useEffect, useCallback } from 'react';
import {
  getAnalyticsStats,
  getDetectionData,
  getTransformData,
  getPerformanceData,
  getPIIBreakdown,
  getConfidenceDistribution,
  getComplianceMetrics,
} from '@/lib/analytics-api';

interface Alert {
  id: string;
  type: 'warning' | 'error' | 'info';
  message: string;
  timestamp: number;
}

export function useAnalytics() {
  const [timeRange, setTimeRange] = useState('24h');
  const [isLoading, setIsLoading] = useState(true);
  const [stats, setStats] = useState({
    totalDetections: 0,
    totalTransformations: 0,
    avgConfidence: 0,
    avgLatency: 0,
  });
  const [detectionData, setDetectionData] = useState<any[]>([]);
  const [transformData, setTransformData] = useState<any[]>([]);
  const [performanceData, setPerformanceData] = useState<any[]>([]);
  const [piiBreakdown, setPIIBreakdown] = useState<any[]>([]);
  const [confidenceData, setConfidenceData] = useState<any[]>([]);
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [complianceMetrics, setComplianceMetrics] = useState({
    overallScore: 0,
    gdprCompliant: false,
    hipaaCompliant: false,
    pciDssCompliant: false,
  });

  const fetchAnalyticsData = useCallback(async () => {
    setIsLoading(true);
    try {
      const [statsData, detection, transform, performance, pii, confidence, compliance] =
        await Promise.all([
          getAnalyticsStats(timeRange),
          getDetectionData(timeRange),
          getTransformData(timeRange),
          getPerformanceData(timeRange),
          getPIIBreakdown(timeRange),
          getConfidenceDistribution(timeRange),
          getComplianceMetrics(),
        ]);

      setStats(statsData);
      setDetectionData(detection);
      setTransformData(transform);
      setPerformanceData(performance);
      setPIIBreakdown(pii);
      setConfidenceData(confidence);
      setComplianceMetrics(compliance);

      // Generate alerts based on thresholds
      const newAlerts: Alert[] = [];
      if (statsData.avgLatency > 1000) {
        newAlerts.push({
          id: Date.now().toString(),
          type: 'warning',
          message: `High latency detected: ${statsData.avgLatency.toFixed(0)}ms`,
          timestamp: Date.now(),
        });
      }
      if (statsData.avgConfidence < 0.7) {
        newAlerts.push({
          id: (Date.now() + 1).toString(),
          type: 'warning',
          message: `Low confidence score: ${(statsData.avgConfidence * 100).toFixed(1)}%`,
          timestamp: Date.now(),
        });
      }
      if (!compliance.gdprCompliant || !compliance.hipaaCompliant || !compliance.pciDssCompliant) {
        newAlerts.push({
          id: (Date.now() + 2).toString(),
          type: 'error',
          message: 'Compliance issues detected',
          timestamp: Date.now(),
        });
      }

      setAlerts(newAlerts);
    } catch (error) {
      console.error('Failed to fetch analytics data:', error);
    } finally {
      setIsLoading(false);
    }
  }, [timeRange]);

  useEffect(() => {
    fetchAnalyticsData();
  }, [fetchAnalyticsData]);

  // Refresh data every 30 seconds
  useEffect(() => {
    const interval = setInterval(() => {
      fetchAnalyticsData();
    }, 30000);

    return () => clearInterval(interval);
  }, [fetchAnalyticsData]);

  return {
    timeRange,
    setTimeRange,
    stats,
    detectionData,
    transformData,
    performanceData,
    piiBreakdown,
    confidenceData,
    alerts,
    complianceMetrics,
    isLoading,
  };
}

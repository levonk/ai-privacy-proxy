'use client';

import ErrorBoundary from '@/components/ErrorBoundary';
import StatCards from '@/components/analytics/StatCards';
import DetectionChart from '@/components/analytics/DetectionChart';
import TransformChart from '@/components/analytics/TransformChart';
import PerformanceChart from '@/components/analytics/PerformanceChart';
import PIIBreakdown from '@/components/analytics/PIIBreakdown';
import ConfidenceDist from '@/components/analytics/ConfidenceDist';
import TimeRangeSelector from '@/components/analytics/TimeRangeSelector';
import AnalyticsExport from '@/components/analytics/AnalyticsExport';
import AlertSystem from '@/components/analytics/AlertSystem';
import ComplianceMetrics from '@/components/analytics/ComplianceMetrics';
import { useAnalytics } from '@/hooks/useAnalytics';

export default function AnalyticsPage() {
  const {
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
  } = useAnalytics();

  return (
    <ErrorBoundary>
      <main className="flex min-h-screen flex-col p-8">
        <div className="max-w-7xl mx-auto w-full">
          <div className="mb-8 flex justify-between items-center">
            <div>
              <h1 className="text-3xl font-bold mb-2">Analytics Dashboard</h1>
              <p className="text-gray-600">Real-time PII detection and transformation analytics</p>
            </div>
            <div className="flex gap-4">
              <TimeRangeSelector
                currentRange={timeRange}
                onRangeChange={setTimeRange}
              />
              <AnalyticsExport
                stats={stats}
                detectionData={detectionData}
                transformData={transformData}
                performanceData={performanceData}
              />
            </div>
          </div>

          <AlertSystem alerts={alerts} />

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 mb-6">
            <StatCards stats={stats} isLoading={isLoading} />
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-6">
            <DetectionChart data={detectionData} isLoading={isLoading} />
            <TransformChart data={transformData} isLoading={isLoading} />
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-6">
            <PerformanceChart data={performanceData} isLoading={isLoading} />
            <PIIBreakdown data={piiBreakdown} isLoading={isLoading} />
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-6">
            <ConfidenceDist data={confidenceData} isLoading={isLoading} />
            <ComplianceMetrics metrics={complianceMetrics} isLoading={isLoading} />
          </div>
        </div>
      </main>
    </ErrorBoundary>
  );
}

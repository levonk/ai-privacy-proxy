'use client';

interface PerformanceChartProps {
  data: {
    timestamp: string;
    latency: number;
    throughput: number;
  }[];
  isLoading: boolean;
}

export default function PerformanceChart({ data, isLoading }: PerformanceChartProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Performance Metrics</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const maxLatency = Math.max(...data.map((d) => d.latency), 1);
  const maxThroughput = Math.max(...data.map((d) => d.throughput), 1);

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Performance Metrics</h3>
      <div className="space-y-4">
        <div>
          <div className="text-sm text-gray-600 mb-2">Latency (ms)</div>
          <div className="h-32 flex items-end gap-2">
            {data.map((point, index) => (
              <div
                key={index}
                className="flex-1 flex flex-col items-center"
                style={{ height: '100%' }}
              >
                <div
                  className="w-full bg-green-500 rounded-t transition-all hover:bg-green-600"
                  style={{
                    height: `${(point.latency / maxLatency) * 100}%`,
                    minHeight: '4px',
                  }}
                  title={`${point.latency}ms`}
                />
                <div className="text-xs text-gray-500 mt-1 truncate w-full text-center">
                  {new Date(point.timestamp).toLocaleTimeString([], {
                    hour: '2-digit',
                    minute: '2-digit',
                  })}
                </div>
              </div>
            ))}
          </div>
        </div>
        <div>
          <div className="text-sm text-gray-600 mb-2">Throughput (req/s)</div>
          <div className="h-32 flex items-end gap-2">
            {data.map((point, index) => (
              <div
                key={index}
                className="flex-1 flex flex-col items-center"
                style={{ height: '100%' }}
              >
                <div
                  className="w-full bg-purple-500 rounded-t transition-all hover:bg-purple-600"
                  style={{
                    height: `${(point.throughput / maxThroughput) * 100}%`,
                    minHeight: '4px',
                  }}
                  title={`${point.throughput} req/s`}
                />
                <div className="text-xs text-gray-500 mt-1 truncate w-full text-center">
                  {new Date(point.timestamp).toLocaleTimeString([], {
                    hour: '2-digit',
                    minute: '2-digit',
                  })}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

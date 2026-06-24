'use client';

interface StatCardsProps {
  stats: {
    totalDetections: number;
    totalTransformations: number;
    avgConfidence: number;
    avgLatency: number;
  };
  isLoading: boolean;
}

export default function StatCards({ stats, isLoading }: StatCardsProps) {
  const cards = [
    {
      title: 'Total Detections',
      value: stats.totalDetections.toLocaleString(),
      change: '+12%',
      positive: true,
    },
    {
      title: 'Total Transformations',
      value: stats.totalTransformations.toLocaleString(),
      change: '+8%',
      positive: true,
    },
    {
      title: 'Avg Confidence',
      value: `${(stats.avgConfidence * 100).toFixed(1)}%`,
      change: '+2%',
      positive: true,
    },
    {
      title: 'Avg Latency',
      value: `${stats.avgLatency.toFixed(0)}ms`,
      change: '-5%',
      positive: true,
    },
  ];

  if (isLoading) {
    return (
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        {[1, 2, 3, 4].map((i) => (
          <div key={i} className="border rounded-lg p-4 animate-pulse">
            <div className="h-4 bg-gray-200 rounded mb-2"></div>
            <div className="h-8 bg-gray-200 rounded"></div>
          </div>
        ))}
      </div>
    );
  }

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
      {cards.map((card, index) => (
        <div key={index} className="border rounded-lg p-4">
          <div className="text-sm text-gray-600 mb-1">{card.title}</div>
          <div className="text-2xl font-bold mb-1">{card.value}</div>
          <div
            className={`text-sm ${
              card.positive ? 'text-green-600' : 'text-red-600'
            }`}
          >
            {card.change}
          </div>
        </div>
      ))}
    </div>
  );
}

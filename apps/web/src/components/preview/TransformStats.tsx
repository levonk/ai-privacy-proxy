'use client';

interface TransformStatsProps {
  stats: {
    total_entities: number;
    transformed_count: number;
    skipped_count: number;
  };
}

export default function TransformStats({ stats }: TransformStatsProps) {
  if (!stats) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Transformation Statistics</h3>
        <p className="text-gray-500 text-sm">No statistics available</p>
      </div>
    );
  }

  const { total_entities, transformed_count, skipped_count } = stats;
  const transformationRate = total_entities > 0 
    ? Math.round((transformed_count / total_entities) * 100) 
    : 0;

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Transformation Statistics</h3>
      <div className="space-y-2">
        <div className="flex justify-between items-center">
          <span className="text-sm text-gray-600">Total Entities</span>
          <span className="font-medium">{total_entities}</span>
        </div>
        <div className="flex justify-between items-center">
          <span className="text-sm text-gray-600">Transformed</span>
          <span className="font-medium text-green-600">{transformed_count}</span>
        </div>
        <div className="flex justify-between items-center">
          <span className="text-sm text-gray-600">Skipped</span>
          <span className="font-medium text-orange-600">{skipped_count}</span>
        </div>
        <div className="border-t pt-2 mt-2">
          <div className="flex justify-between items-center">
            <span className="text-sm text-gray-600">Transformation Rate</span>
            <span className="font-bold">{transformationRate}%</span>
          </div>
          <div className="h-2 bg-gray-200 rounded-full overflow-hidden mt-1">
            <div
              className="h-full bg-green-500 transition-all duration-300"
              style={{ width: `${transformationRate}%` }}
            />
          </div>
        </div>
      </div>
    </div>
  );
}

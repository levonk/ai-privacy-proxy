'use client';

interface TimeRangeSelectorProps {
  currentRange: string;
  onRangeChange: (range: string) => void;
}

const TIME_RANGES = [
  { id: '1h', label: '1 Hour', description: 'Last hour' },
  { id: '24h', label: '24 Hours', description: 'Last 24 hours' },
  { id: '7d', label: '7 Days', description: 'Last 7 days' },
  { id: '30d', label: '30 Days', description: 'Last 30 days' },
  { id: '90d', label: '90 Days', description: 'Last 90 days' },
];

export default function TimeRangeSelector({ currentRange, onRangeChange }: TimeRangeSelectorProps) {
  return (
    <div className="flex items-center gap-2">
      <label className="text-sm font-medium text-gray-600">Time Range:</label>
      <select
        value={currentRange}
        onChange={(e) => onRangeChange(e.target.value)}
        className="border rounded px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
      >
        {TIME_RANGES.map((range) => (
          <option key={range.id} value={range.id}>
            {range.label}
          </option>
        ))}
      </select>
    </div>
  );
}

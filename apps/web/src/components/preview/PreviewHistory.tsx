'use client';

interface HistoryEntry {
  id: string;
  text: string;
  timestamp: number;
  piiCount: number;
}

interface PreviewHistoryProps {
  history: HistoryEntry[];
  onSelect: (text: string) => void;
  onClear: () => void;
}

export default function PreviewHistory({ history, onSelect, onClear }: PreviewHistoryProps) {
  if (history.length === 0) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Preview History</h3>
        <p className="text-gray-500 text-sm">No recent previews</p>
      </div>
    );
  }

  const formatTimestamp = (timestamp: number) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);

    if (diffMins < 1) return 'Just now';
    if (diffMins < 60) return `${diffMins}m ago`;
    if (diffHours < 24) return `${diffHours}h ago`;
    return date.toLocaleDateString();
  };

  return (
    <div className="border rounded-lg p-4">
      <div className="flex justify-between items-center mb-3">
        <h3 className="text-lg font-semibold">Preview History</h3>
        <button
          onClick={onClear}
          className="text-sm text-red-600 hover:text-red-700"
        >
          Clear
        </button>
      </div>
      <div className="space-y-2 max-h-64 overflow-y-auto">
        {history.map((entry) => (
          <button
            key={entry.id}
            onClick={() => onSelect(entry.text)}
            className="w-full text-left p-2 border rounded hover:bg-gray-50 transition-colors"
          >
            <div className="flex justify-between items-start mb-1">
              <span className="text-xs text-gray-500">
                {formatTimestamp(entry.timestamp)}
              </span>
              <span className="text-xs bg-blue-100 text-blue-800 px-2 py-0.5 rounded">
                {entry.piiCount} PII
              </span>
            </div>
            <div className="text-sm truncate">
              {entry.text}
            </div>
          </button>
        ))}
      </div>
    </div>
  );
}

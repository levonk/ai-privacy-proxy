'use client';

interface ModeSwitcherProps {
  currentMode: string;
  onModeChange: (mode: string) => void;
}

const TRANSFORMATION_MODES = [
  { id: 'redact', label: 'Redact', description: 'Replace with [REDACTED]' },
  { id: 'mask', label: 'Mask', description: 'Replace with asterisks' },
  { id: 'hash', label: 'Hash', description: 'Replace with SHA256 hash' },
  { id: 'tokenize', label: 'Tokenize', description: 'Replace with unique tokens' },
  { id: 'fictitious', label: 'Fictitious', description: 'Replace with fake data' },
  { id: 'none', label: 'None', description: 'No transformation' },
];

export default function ModeSwitcher({ currentMode, onModeChange }: ModeSwitcherProps) {
  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Transformation Mode</h3>
      <div className="grid grid-cols-2 md:grid-cols-3 gap-2">
        {TRANSFORMATION_MODES.map((mode) => (
          <button
            key={mode.id}
            onClick={() => onModeChange(mode.id)}
            className={`p-3 rounded border-2 transition-colors ${
              currentMode === mode.id
                ? 'border-blue-500 bg-blue-50'
                : 'border-gray-200 hover:border-gray-300'
            }`}
          >
            <div className="font-medium">{mode.label}</div>
            <div className="text-xs text-gray-600 mt-1">{mode.description}</div>
          </button>
        ))}
      </div>
    </div>
  );
}

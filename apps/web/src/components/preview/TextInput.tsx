'use client';

import { useState } from 'react';

interface TextInputProps {
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
}

export default function TextInput({ value, onChange, placeholder }: TextInputProps) {
  const [isFocused, setIsFocused] = useState(false);

  return (
    <div className="border rounded-lg overflow-hidden">
      <textarea
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onFocus={() => setIsFocused(true)}
        onBlur={() => setIsFocused(false)}
        placeholder={placeholder}
        className={`w-full h-64 p-4 resize-none focus:outline-none transition-colors ${
          isFocused ? 'bg-white' : 'bg-gray-50'
        }`}
        style={{ fontFamily: 'monospace' }}
      />
      <div className="bg-gray-100 px-4 py-2 text-sm text-gray-600 flex justify-between">
        <span>{value.length} characters</span>
        <span>{value.split(/\s+/).filter(Boolean).length} words</span>
      </div>
    </div>
  );
}

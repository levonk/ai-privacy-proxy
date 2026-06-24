'use client';

import { useState } from 'react';
import ErrorBoundary from '@/components/ErrorBoundary';
import TextInput from '@/components/preview/TextInput';
import PIIHighlighter from '@/components/preview/PIIHighlighter';
import ModeSwitcher from '@/components/preview/ModeSwitcher';
import SideBySide from '@/components/preview/SideBySide';
import EntityDetails from '@/components/preview/EntityDetails';
import ConfidenceDisplay from '@/components/preview/ConfidenceDisplay';
import TransformStats from '@/components/preview/TransformStats';
import PreviewHistory from '@/components/preview/PreviewHistory';
import PreviewExport from '@/components/preview/PreviewExport';
import { usePreview } from '@/hooks/usePreview';

export default function PreviewPage() {
  const {
    text,
    setText,
    detectedPII,
    transformedText,
    transformationMode,
    setTransformationMode,
    confidence,
    stats,
    history,
    addToHistory,
    clearHistory,
  } = usePreview();

  return (
    <ErrorBoundary>
      <main className="flex min-h-screen flex-col p-8">
        <div className="max-w-7xl mx-auto w-full">
          <div className="mb-8">
            <h1 className="text-3xl font-bold mb-2">Real-time PII Preview</h1>
            <p className="text-gray-600">Test PII detection and transformation interactively</p>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
            <div className="lg:col-span-2 space-y-6">
              <TextInput
                value={text}
                onChange={setText}
                placeholder="Enter text to analyze for PII..."
              />

              <ModeSwitcher
                currentMode={transformationMode}
                onModeChange={setTransformationMode}
              />

              <SideBySide
                original={text}
                transformed={transformedText}
                detectedPII={detectedPII}
              />

              <div className="grid grid-cols-2 gap-4">
                <ConfidenceDisplay confidence={confidence} />
                <TransformStats stats={stats} />
              </div>
            </div>

            <div className="space-y-6">
              <EntityDetails detectedPII={detectedPII} />
              <PreviewHistory
                history={history}
                onSelect={setText}
                onClear={clearHistory}
              />
              <PreviewExport
                original={text}
                transformed={transformedText}
                detectedPII={detectedPII}
              />
            </div>
          </div>
        </div>
      </main>
    </ErrorBoundary>
  );
}

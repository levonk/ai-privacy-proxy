'use client';

import { useState, useEffect, useCallback } from 'react';
import { detectPII, transformText, type PIIEntity } from '@/lib/preview-api';
import { debounce } from '@/lib/debounce';

interface HistoryEntry {
  id: string;
  text: string;
  timestamp: number;
  piiCount: number;
}

interface TransformStats {
  total_entities: number;
  transformed_count: number;
  skipped_count: number;
}

export function usePreview() {
  const [text, setText] = useState('');
  const [detectedPII, setDetectedPII] = useState<PIIEntity[]>([]);
  const [transformedText, setTransformedText] = useState('');
  const [transformationMode, setTransformationMode] = useState('redact');
  const [confidence, setConfidence] = useState(0);
  const [stats, setStats] = useState<TransformStats>({
    total_entities: 0,
    transformed_count: 0,
    skipped_count: 0,
  });
  const [history, setHistory] = useState<HistoryEntry[]>([]);

  // Debounced detection function
  const debouncedDetection = useCallback(
    debounce(async (inputText: string) => {
      if (!inputText.trim()) {
        setDetectedPII([]);
        setConfidence(0);
        setTransformedText('');
        setStats({
          total_entities: 0,
          transformed_count: 0,
          skipped_count: 0,
        });
        return;
      }

      const result = await detectPII(inputText);
      setDetectedPII(result.entities);
      setConfidence(result.confidence);

      // Apply transformation
      if (transformationMode !== 'none' && result.entities.length > 0) {
        const transformResult = await transformText(inputText, transformationMode, result.entities);
        setTransformedText(transformResult.transformed_text);
        setStats(transformResult.stats);
      } else {
        setTransformedText(inputText);
        setStats({
          total_entities: result.entities.length,
          transformed_count: 0,
          skipped_count: result.entities.length,
        });
      }
    }, 500),
    [transformationMode]
  );

  // Handle text changes with debouncing
  useEffect(() => {
    debouncedDetection(text);
  }, [text, debouncedDetection]);

  // Handle transformation mode changes
  useEffect(() => {
    if (detectedPII.length > 0 && transformationMode !== 'none') {
      transformText(text, transformationMode, detectedPII).then((result) => {
        setTransformedText(result.transformed_text);
        setStats(result.stats);
      });
    } else {
      setTransformedText(text);
      setStats({
        total_entities: detectedPII.length,
        transformed_count: 0,
        skipped_count: detectedPII.length,
      });
    }
  }, [transformationMode, detectedPII, text]);

  // Add to history when detection completes
  useEffect(() => {
    if (detectedPII.length > 0 && text.trim()) {
      const newEntry: HistoryEntry = {
        id: Date.now().toString(),
        text: text,
        timestamp: Date.now(),
        piiCount: detectedPII.length,
      };

      setHistory((prev) => {
        const filtered = prev.filter((entry) => entry.text !== text);
        return [newEntry, ...filtered].slice(0, 10);
      });
    }
  }, [detectedPII, text]);

  const addToHistory = useCallback((entryText: string) => {
    const newEntry: HistoryEntry = {
      id: Date.now().toString(),
      text: entryText,
      timestamp: Date.now(),
      piiCount: detectedPII.length,
    };

    setHistory((prev) => {
      const filtered = prev.filter((entry) => entry.text !== entryText);
      return [newEntry, ...filtered].slice(0, 10);
    });
  }, [detectedPII]);

  const clearHistory = useCallback(() => {
    setHistory([]);
  }, []);

  return {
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
  };
}

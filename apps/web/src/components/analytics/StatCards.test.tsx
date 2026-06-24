import { render, screen } from '@testing-library/react';
import StatCards from './StatCards';

describe('StatCards', () => {
  it('renders all stat cards', () => {
    const stats = {
      totalDetections: 1000,
      totalTransformations: 800,
      avgConfidence: 0.85,
      avgLatency: 150,
    };
    render(<StatCards stats={stats} isLoading={false} />);
    
    expect(screen.getByText('Total Detections')).toBeInTheDocument();
    expect(screen.getByText('Total Transformations')).toBeInTheDocument();
    expect(screen.getByText('Avg Confidence')).toBeInTheDocument();
    expect(screen.getByText('Avg Latency')).toBeInTheDocument();
  });

  it('displays correct values', () => {
    const stats = {
      totalDetections: 1000,
      totalTransformations: 800,
      avgConfidence: 0.85,
      avgLatency: 150,
    };
    render(<StatCards stats={stats} isLoading={false} />);
    
    expect(screen.getByText('1,000')).toBeInTheDocument();
    expect(screen.getByText('800')).toBeInTheDocument();
    expect(screen.getByText('85.0%')).toBeInTheDocument();
    expect(screen.getByText('150ms')).toBeInTheDocument();
  });

  it('shows loading state', () => {
    const stats = {
      totalDetections: 0,
      totalTransformations: 0,
      avgConfidence: 0,
      avgLatency: 0,
    };
    render(<StatCards stats={stats} isLoading={true} />);
    
    const loadingElements = screen.getAllByRole('generic');
    expect(loadingElements.length).toBeGreaterThan(0);
  });
});

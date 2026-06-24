import { render, screen } from '@testing-library/react';
import ConfidenceDisplay from './ConfidenceDisplay';

describe('ConfidenceDisplay', () => {
  it('displays confidence percentage', () => {
    render(<ConfidenceDisplay confidence={0.85} />);
    expect(screen.getByText('85%')).toBeInTheDocument();
  });

  it('shows high confidence for 80%+', () => {
    render(<ConfidenceDisplay confidence={0.85} />);
    expect(screen.getByText('High confidence detection')).toBeInTheDocument();
  });

  it('shows moderate confidence for 60-79%', () => {
    render(<ConfidenceDisplay confidence={0.65} />);
    expect(screen.getByText('Moderate confidence detection')).toBeInTheDocument();
  });

  it('shows low confidence for below 40%', () => {
    render(<ConfidenceDisplay confidence={0.35} />);
    expect(screen.getByText('Low confidence detection')).toBeInTheDocument();
  });
});

import { render, screen, fireEvent } from '@testing-library/react';
import { TransformationModeSelector } from './TransformationModeSelector';

describe('TransformationModeSelector', () => {
  const mockOnChange = jest.fn();

  beforeEach(() => {
    mockOnChange.mockClear();
  });

  it('renders with default props', () => {
    render(
      <TransformationModeSelector
        value="RedactSameLength"
        onChange={mockOnChange}
      />
    );

    expect(screen.getByLabelText(/transformation mode/i)).toBeInTheDocument();
  });

  it('displays current value', () => {
    render(
      <TransformationModeSelector
        value="HashSubstitution"
        onChange={mockOnChange}
      />
    );

    expect(screen.getByText('Hash Substitution')).toBeInTheDocument();
  });

  it('calls onChange when mode is selected', () => {
    render(
      <TransformationModeSelector
        value="RedactSameLength"
        onChange={mockOnChange}
      />
    );

    const select = screen.getByLabelText(/transformation mode/i);
    fireEvent.click(select);

    const hashOption = screen.getByText('Hash Substitution');
    fireEvent.click(hashOption);

    expect(mockOnChange).toHaveBeenCalledWith('HashSubstitution');
  });

  it('is disabled when disabled prop is true', () => {
    render(
      <TransformationModeSelector
        value="RedactSameLength"
        onChange={mockOnChange}
        disabled
      />
    );

    const select = screen.getByLabelText(/transformation mode/i);
    expect(select).toBeDisabled();
  });

  it('renders custom label', () => {
    render(
      <TransformationModeSelector
        value="RedactSameLength"
        onChange={mockOnChange}
        label="Custom Label"
      />
    );

    expect(screen.getByText('Custom Label')).toBeInTheDocument();
  });

  it('renders custom description', () => {
    render(
      <TransformationModeSelector
        value="RedactSameLength"
        onChange={mockOnChange}
        description="Custom description"
      />
    );

    expect(screen.getByText('Custom description')).toBeInTheDocument();
  });
});

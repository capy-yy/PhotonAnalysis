import rawTokens from '../../../docs/design-tokens.json';

export type DesignTokens = typeof rawTokens;

export const designTokens: DesignTokens = rawTokens;
export const moveGradeTokens = rawTokens.move_grades;
export const feedbackChipTokens = rawTokens.feedback_chips;
export const evalBarTokens = rawTokens.eval_bar;
export const diasmpResourceTokens = rawTokens.diasmp_resources;

import type { Meta, StoryObj } from '@storybook/react';
import { Card } from './Card';

export default {
  component: Card,
} satisfies Meta<typeof Card>;

export const Default: StoryObj = {
  args: {},
};

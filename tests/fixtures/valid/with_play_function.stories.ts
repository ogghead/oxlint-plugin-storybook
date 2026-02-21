import { expect, userEvent } from '@storybook/test';

export default {
  component: 'Button',
};

export const Primary = {
  play: async () => {
    await userEvent.click(document.body);
    await expect(document.body).toBeTruthy();
  },
};

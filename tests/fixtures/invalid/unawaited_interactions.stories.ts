// Invalid: interaction calls in play functions must be awaited.
export default {
  component: 'Button',
};

export const Primary = {
  play: async () => {
    userEvent.click(document.body);
  },
};

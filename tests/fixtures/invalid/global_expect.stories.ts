// Invalid: expect() must come from @storybook/test, not used as a global.
export default {
  component: 'Button',
};

export const Primary = {
  play: async () => {
    expect(document.body).toBeTruthy();
  },
};

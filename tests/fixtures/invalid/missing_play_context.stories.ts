// Invalid: when calling another story's play function, pass the context argument.
export default {
  component: 'Button',
};

export const Primary = {
  play: async () => {
    Secondary.play();
  },
};

export const Secondary = {
  play: async () => {},
};

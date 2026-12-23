// The font and the weight of the words, for the desktop, the control center
// and Notchi. An empty font and a weight of 0 leave each as it was drawn.
function wordsOn(root, { font, weight } = {}) {
  font ? root.style.setProperty('--font', JSON.stringify(font)) : root.style.removeProperty('--font');
  weight ? root.style.setProperty('--weight', weight) : root.style.removeProperty('--weight');
  root.classList.toggle('weighted', !!weight);
}

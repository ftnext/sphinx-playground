class ExpandingList extends HTMLElement {
  constructor() {
    super();

    const items = this.querySelectorAll("li");

    for (const item of items) {
      item.addEventListener("click", () => {
        console.log(`${item.textContent} clicked`);
      });
    }
  }
}

customElements.define("expanding-list", ExpandingList);

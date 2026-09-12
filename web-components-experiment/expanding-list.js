class ExpandingList extends HTMLElement {
  constructor() {
    super();

    const items = this.querySelectorAll("li");

    for (const item of items) {
      const childList = item.querySelector(":scope > ul");

      if (childList) {
        item.addEventListener("click", (event) => {
          event.stopPropagation();
          item.classList.toggle("open");
        });
      }
    }
  }
}

customElements.define("expanding-list", ExpandingList);

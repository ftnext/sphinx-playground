class ExpandingList extends HTMLElement {
  constructor() {
    super();

    console.log("expanding-list created");
  }
}

customElements.define("expanding-list", ExpandingList);

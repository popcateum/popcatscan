export interface ChartAnchor {
  x: number;
  y: number;
  element: Element;
}

export class ChartInspection<T> {
  active = $state.raw<(ChartAnchor & { value: T }) | null>(null);
  pinned = $state.raw<Element | null>(null);

  clear = () => {
    this.active = null;
    this.pinned = null;
  };

  show(value: T, element: Element, x: number, y: number) {
    if (element !== this.pinned) this.pinned = null;
    const rect = element.getBoundingClientRect();
    this.active = { value, element, x: x - rect.left, y: y - rect.top };
  }

  // A mark can be an HTML button or a focusable SVG shape.
  mark = (element: Element, value: T) => {
    const focus = () => {
      const rect = element.getBoundingClientRect();
      this.show(value, element, rect.left + rect.width / 2, rect.top + rect.height / 2);
    };
    const inspect = (event: Event) => {
      if (event instanceof PointerEvent && event.pointerType === 'touch') return;
      if (event instanceof MouseEvent) {
        this.show(value, element, event.clientX, event.clientY);
      }
    };
    const toggle = (event: Event) => {
      if (this.pinned === element) return this.clear();
      if (event instanceof MouseEvent && event.detail > 0) {
        this.show(value, element, event.clientX, event.clientY);
      } else {
        focus();
      }
      this.pinned = element;
    };
    const leave = (event: Event) => {
      if (this.active?.element !== element) return;
      if (event.type === 'blur' || (this.pinned !== element && !element.matches(':focus-visible')))
        this.clear();
    };
    const key = (event: Event) => {
      if (!(event instanceof KeyboardEvent) || !(element instanceof SVGElement)) return;
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        toggle(event);
      }
    };
    const controller = new AbortController();
    const options = { signal: controller.signal };
    element.addEventListener('pointermove', inspect, options);
    element.addEventListener('pointerenter', inspect, options);
    element.addEventListener('pointerleave', leave, options);
    element.addEventListener('focus', focus, options);
    element.addEventListener('blur', leave, options);
    element.addEventListener('click', toggle, options);
    element.addEventListener('keydown', key, options);
    return {
      update(next: T) {
        value = next;
      },
      destroy: () => {
        controller.abort();
        if (this.active?.element === element) this.clear();
      },
    };
  };
}

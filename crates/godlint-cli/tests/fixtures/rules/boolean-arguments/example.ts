export function report(printer: Printer): void {
  printer.status(true, false);
  render(false, "title", true);
  printer.status(true);
  render({ verbose: true, colour: false });
}

export function report(printer: Printer): void {
  printer.status(Verbosity.Quiet, Colour.Off);
  printer.status({ verbose: true, colour: false });
  printer.enable(true);
}

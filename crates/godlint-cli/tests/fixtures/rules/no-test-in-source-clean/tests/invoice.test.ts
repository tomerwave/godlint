import { total } from "../src/invoice";

it("adds line items", () => {
  expect(total([1, 2])).toBe(3);
});

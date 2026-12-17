import type { DeleteStep } from "./delete-step";

/** The two questions before a site is deleted: only Yes on the second one deletes. */
export const DELETE_STEPS: DeleteStep[] = [
  {
    question: (name: string) => `Do you want to delete ${name}?`,
    refusals: ["No", "I don't want to"]
  },
  {
    question: () => "Are you sure?",
    refusals: ["No", "Hell no"]
  }
];

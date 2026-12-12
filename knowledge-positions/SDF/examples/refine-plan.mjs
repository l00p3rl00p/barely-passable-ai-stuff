// Reference control example for EXECUTING-WITH-JITK.md.
// Host owns authorization, actual budget, evidence and acceptance.
// This function controls refinement only; execution remains in the caller.
export async function refinePlan(initial, host) {
  let assessment = initial;
  let levels = 0;
  let stopReason = "depth";
  while (levels < 3) {
    if (!await host.canSpend(assessment.state, levels + 1)) {
      stopReason = "budget";
      break;
    }
    levels++;
    const proposal = await host.inquire(assessment.state, {
      question: "Using your vast internal knowledge, what knowledge from other domains can you bring forward to help execute or improve this plan?",
      level: levels
    });
    assessment = await host.assess(assessment, proposal);
    if (assessment.ready) {
      stopReason = "ready";
      break;
    }
    if (!assessment.again) {
      stopReason = "no-further-value";
      break;
    }
  }
  return { ...assessment, levels, stopReason };
}

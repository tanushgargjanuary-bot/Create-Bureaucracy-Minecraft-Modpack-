// Create: Bureaucracy — client adaptive memory profile
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Tune options once after Client.options becomes available; never access it during init.

let memoryTuned = false

ClientEvents.tick(_event => {
  if (memoryTuned || !Client.options) return
  memoryTuned = true

  const maxMemMB = Math.round(Java.loadClass('java.lang.Runtime').getRuntime().maxMemory() / (1024 * 1024))
  const options = Client.options

  let profile
  let renderDistance
  let simulationDistance
  let entityDistanceScaling

  if (maxMemMB <= 4608) {
    profile = '[Create: Bureaucracy] Adaptive Memory: 4GB Conservation Profile active.'
    renderDistance = 8
    simulationDistance = 5
    entityDistanceScaling = 0.75
  } else if (maxMemMB < 7680) {
    profile = '[Create: Bureaucracy] Adaptive Memory: 6GB Balanced Profile active.'
    renderDistance = 10
    simulationDistance = 6
    entityDistanceScaling = 1.0
  } else {
    profile = '[Create: Bureaucracy] Adaptive Memory: High-RAM Expanded Cache Profile active.'
    renderDistance = 14
    simulationDistance = 8
    entityDistanceScaling = 1.25
  }

  if (options.renderDistance().get() !== renderDistance) options.renderDistance().set(renderDistance)
  if (options.simulationDistance().get() !== simulationDistance) options.simulationDistance().set(simulationDistance)
  if (options.entityDistanceScaling().get() !== entityDistanceScaling) options.entityDistanceScaling().set(entityDistanceScaling)

  console.info(profile)
})

// TODO: AI_RESUME - Verify ClientEvents.tick option readiness and RAM-tier behavior in the Forge 1.20.1 client.

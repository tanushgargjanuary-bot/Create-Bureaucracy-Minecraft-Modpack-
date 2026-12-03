// Create: Bureaucracy — manifest-driven Create recipe registration
// Target: Minecraft 1.20.1 / Forge / KubeJS 6
// Vanilla recipe removals and progression gates remain in chapter gate files.

const BUREAUCRACY_MANIFEST_MACHINES = new Set([
  'cutting', 'splashing', 'smoking', 'pressing', 'mixing', 'compacting',
  'sequenced_assembly'
])

ServerEvents.recipes(event => {
  const manifest = JsonIO.read('config/bureaucracy/recipes_manifest.json')
  if (!manifest || !Array.isArray(manifest.recipes)) {
    console.error('[Bureaucracy Manifest] Missing or invalid recipes array.')
    return
  }

  const registeredIds = new Set()
  manifest.recipes.forEach(recipe => {
    if (!recipe || !recipe.id || !BUREAUCRACY_MANIFEST_MACHINES.has(recipe.machine)) {
      console.error('[Bureaucracy Manifest] Skipping malformed recipe entry.')
      return
    }
    if (registeredIds.has(recipe.id)) {
      console.error('[Bureaucracy Manifest] Duplicate recipe ID ' + recipe.id + '; skipping duplicate registration.')
      return
    }
    registeredIds.add(recipe.id)
    if (!Number.isInteger(recipe.chapter) || recipe.chapter < 1 || recipe.chapter > 9) {
      console.error('[Bureaucracy Manifest] ' + recipe.id + ' has an invalid chapter.')
      return
    }

    const inputs = Array.isArray(recipe.inputs) ? recipe.inputs : []
    const outputs = Array.isArray(recipe.outputs) ? recipe.outputs : []
    if (inputs.length === 0 || outputs.length === 0) {
      console.error('[Bureaucracy Manifest] ' + recipe.id + ' has empty inputs/outputs.')
      return
    }

    let registered
    switch (recipe.machine) {
      case 'cutting':
        registered = event.recipes.create.cutting(outputs.length === 1 ? outputs[0] : outputs, inputs[0])
        break
      case 'splashing':
        registered = event.recipes.create.splashing(outputs[0], inputs[0])
        break
      case 'smoking':
        // Smoker processing is a vanilla Minecraft recipe type exposed directly on RecipesEventJS.
        // Create's Encased Fan can apply this recipe when supplied with fire/heat.
        registered = event.smoking(outputs[0], inputs[0])
        break
      case 'pressing':
        registered = event.recipes.create.pressing(outputs.length === 1 ? outputs[0] : outputs, inputs[0])
        break
      case 'mixing': {
        const mixingInputs = inputs.slice()
        if (recipe.catalyst) mixingInputs.push(recipe.catalyst)
        registered = event.recipes.create.mixing(outputs, mixingInputs)
        if (recipe.heated) registered.heated()
        break
      }
      case 'compacting': {
        const compactingInputs = inputs.slice()
        if (recipe.catalyst) compactingInputs.push(recipe.catalyst)
        registered = event.recipes.create.compacting(outputs, compactingInputs)
        break
      }
      case 'sequenced_assembly': {
        if (!recipe.transitional_item || !Array.isArray(recipe.sequence) || recipe.sequence.length === 0) {
          console.error('[Bureaucracy Manifest] ' + recipe.id + ' lacks sequence/transitional_item.')
          return
        }
        const sequence = recipe.sequence.map(step => {
          const stepInputs = Array.isArray(step.inputs) ? step.inputs : []
          const held = stepInputs[0] || recipe.transitional_item
          const ingredient = stepInputs.length > 1 ? stepInputs : held
          switch (step.machine) {
            case 'deploying': return event.recipes.create.deploying(recipe.transitional_item, ingredient)
            case 'pressing': return event.recipes.create.pressing(recipe.transitional_item, held)
            case 'cutting': return event.recipes.create.cutting(recipe.transitional_item, held)
            default:
              console.error('[Bureaucracy Manifest] Unsupported sequence stage ' + step.machine + ' in ' + recipe.id)
              return null
          }
        }).filter(step => step !== null)
        if (sequence.length !== recipe.sequence.length) return
        registered = event.recipes.create.sequenced_assembly(outputs, recipe.transitional_item, sequence)
          .transitionalItem(recipe.transitional_item)
          .loops(recipe.loops || 1)
        break
      }
    }
    if (registered && typeof registered.id === 'function') registered.id('bureaucracy:' + recipe.id)
  })
})

// TODO: AI_RESUME - Validate every manifest recipe ID and machine serializer in the installed Create 1.20.1 build.

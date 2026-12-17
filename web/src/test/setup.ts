// Real styles, so visibility and layout assertions see what users see.
import '@/app/styles/index.css'

// Animations end at once, so a popup that closes is gone by the next assertion, as it is for a
// person with reduced motion.
const instant = document.createElement('style')
instant.textContent =
  '*, ::before, ::after { animation-duration: 0s !important; transition-duration: 0s !important; }'
document.head.append(instant)

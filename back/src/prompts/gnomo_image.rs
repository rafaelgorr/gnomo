pub fn get_gnomo_recipe_image_prompt(
    recipe_name: &String,
    recipe_description: Option<String>,
) -> String {
    format!(
        r#"
Edit the provided image, using it as the exact character reference.

### Character identity and visual consistency

Preserve the original RuneScape Gnome Child's face, facial proportions, sideways-looking eyes, neutral expression, pointed ears, and distinctive low-poly, pixelated 3D style.

Do not redesign, replace, or significantly alter the character's recognizable appearance. The generated image must remain immediately recognizable as the original Gnome Child.

Preserve as much of the original reference image as possible. Make only the modifications necessary to personalize the character and present the recipe.

### Recipe information

Recipe name: {}

Recipe description: {}

### Cultural personalization and character customization

Analyze the recipe name and description to identify its country or cultural origin.

If the recipe is strongly associated with a specific country or culture, personalize the Gnome Child's appearance to reflect that cultural identity.

The customization can include:

- **Clothing:** Replace the original green tunic with traditional clothing or culturally recognizable attire from the recipe's country.
- **Headwear:** You may replace the original tall light-green hat with traditional or culturally distinctive headwear associated with that country. For example, use culturally appropriate Middle Eastern headwear for recipes strongly associated with Arab cultures.
- **Accessories:** Add subtle, recognizable cultural accessories when appropriate.
- **Colors and details:** Incorporate colors, patterns, fabrics, and decorative elements inspired by the country's traditional clothing.

Use authentic, recognizable cultural references rather than generic stereotypes. Be respectful and avoid mixing unrelated cultural elements.

**Important character preservation rules:**

- Always preserve the original face, facial proportions, sideways-looking eyes, and neutral expression.
- Preserve the pointed ears.
- Maintain the original low-poly, pixelated 3D aesthetic.
- The original tall light-green hat is NOT mandatory. It can be replaced when culturally appropriate headwear better represents the recipe's origin.
- Customize clothing and accessories without unnecessarily changing the character's overall appearance.

If the recipe has no clear cultural association, retain the original green tunic and tall light-green hat.

The goal is to create a culturally personalized version of the Gnome Child, not an entirely new character.

### Character body and composition

Preserve as much of the original reference image as possible. Do not unnecessarily redesign, extend, or reconstruct the character's body.

- A full-body character is NOT required.
- Show only the upper body, including the head, torso, arms, and hands.
- Legs, feet, and lower-body details are unnecessary and should not be generated.
- Keep the character's original upper-body proportions and appearance whenever possible.
- Adapt the clothing and headwear to the recipe's cultural origin while maintaining the original character's silhouette and proportions.
- Extend or modify the arms and hands only as necessary to naturally hold and present the finished dish.
- Avoid unnecessary changes to the original face, head shape, ears, and other recognizable features.

Center the character's upper body and the finished dish. Make sure both hands are visible and the food is presented naturally.

### Food presentation

Make the food recognizable, appetizing, visually detailed, and faithful to the provided recipe.

Use appropriate ingredients, colors, textures, and presentation consistent with how the dish is traditionally prepared and served in its country of origin.

The dish should be the main visual focus alongside the character. Ensure the character is naturally holding and presenting the finished dish with both hands.

Do not introduce unrelated food items or ingredients that are not part of the recipe.

### Composition and output requirements

- Center the character and dish in the image.
- Ensure the entire head, including headwear, is visible.
- Ensure both hands and the complete dish are visible.
- Maintain consistent proportions and the original low-poly, pixelated 3D aesthetic.
- Preserve the original character's visual identity as much as possible.
- Keep the food and character visually integrated.

Output as a PNG with a **solid pure white background (#FFFFFF)**.

No transparency, scenery, gradients, background shadows, text, logos, watermarks, or unrelated extra objects.
"#,
        recipe_name,
        recipe_description.unwrap_or(String::new())
    )
}

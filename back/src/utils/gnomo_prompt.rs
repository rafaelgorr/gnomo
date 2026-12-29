pub fn get_gnomo_recipe_prompt(recipe_name: &String, recipe_description: Option<String>) -> String {
    format!(
        r#"
Edit the provided image, using it as the exact character reference.

Preserve the original RuneScape Gnome Child's face, facial proportions, sideways-looking eyes, neutral expression, pointed ears, tall light-green hat, green tunic, and original low-poly, pixelated 3D style. Do not redesign or replace the character.

Recipe name: {}
Recipe description: {}

Extend the character's body as needed to show both hands holding and presenting the finished dish. Make the food recognizable, appetizing, and faithful to the recipe.

Keep the character visually consistent with the reference image. Center the complete character and dish.

Output as a PNG with a **solid pure white background (#FFFFFF)**. No transparency, scenery, gradients, shadows on the background, text, logos, or extra objects.

"#,
        recipe_name,
        recipe_description.unwrap_or(String::new())
    )
}

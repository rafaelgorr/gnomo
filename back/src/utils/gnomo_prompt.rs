pub fn get_gnomo_recipe_prompt(recipe_name: &String, recipe_description: Option<String>) -> String {
    format!(
        r#"
Create the iconic RuneScape Gnome Child, preserving its original face, sideways-looking eyes, neutral expression, large pointed ears, tall light-green cone hat, and green tunic.

Recipe name: {}
Recipe description: {}

Show the Gnome Child holding and presenting the finished dish with both hands. Make the food recognizable and visually appealing, accurately reflecting the recipe ingredients.

Keep the original low-poly, pixelated 3D RuneScape style, with soft shading and chunky edges. Centered composition, transparent background, no text or extra elements.
"#,
        recipe_name,
        recipe_description.unwrap_or(String::new())
    )
}

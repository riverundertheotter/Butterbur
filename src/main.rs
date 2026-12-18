use core::num;
use std::env;
use std::fs;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use std::vec;
use dotenvy::dotenv;
use rand::random_range;

use serenity::async_trait;
use serenity::builder::{CreateAttachment, CreateMessage, CreatePoll, CreatePollAnswer};
use serenity::model::channel::{Message, ReactionType};
use serenity::model::gateway::Ready;
use serenity::prelude::*;

const BABY_EMOJIS: &[char] = &['🥹', '🥰', '👶', '🍼', '✨', '💖', '🧸', '😍'];

struct Handler;

pub async fn send_message(msg: &Message, ctx: &Context, reply: &str) {
    if let Err(why) = msg.channel_id.say(&ctx.http, reply).await {
        println!("Error sending message: {why:?}");
    }
}

pub async fn send_quote(ctx: &Context, msg: &Message) {
    // Generate a random index i from 0 -> quotefile.txt.len() -1
    // Read input from file until index i
    // Call send_message to send the quote
    let mut quotes : Vec<String> = vec![];
    // check if exists at current path
    if let Ok(lines) = read_lines("../resources/quotes.txt") {
        // consume the iterator, returns (optionally) a string
        for line in lines.map_while(Result::ok) {
            quotes.push(line);
        }
    }
    let idx: usize = random_range(0..=quotes.len());
    let reply: &str;
    if idx < 1 {
        reply = "Error! Quote file is empty :("
    } else {
        reply = &quotes[idx];
    }

    send_message(msg, ctx, reply);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn is_image_file(path: &PathBuf) -> bool {
    if !path.is_file() {
        return false;
    }

    match path.extension().and_then(|ext| ext.to_str()).map(str::to_lowercase) {
        Some(ext) => matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp"),
        None => false,
    }
}

async fn send_baby(msg: &Message, ctx: &Context) {
    let entries = match fs::read_dir("resources") {
        Ok(entries) => entries,
        Err(why) => {
            println!("Error reading resources directory: {why:?}");
            send_message(msg, ctx, "Could not access the `resources` folder.").await;
            return;
        }
    };

    let images: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(is_image_file)
        .collect();

    if images.is_empty() {
        send_message(msg, ctx, "No images found in `resources`.").await;
        return;
    }

    let image_index = random_range(0..images.len());
    let chosen_path = &images[image_index];

    match CreateAttachment::path(chosen_path).await {
        Ok(file) => {
            let builder = CreateMessage::new().add_file(file);
            match msg.channel_id.send_message(&ctx.http, builder).await {
                Ok(sent_msg) => {
                    let emoji_index = random_range(0..BABY_EMOJIS.len());
                    let reaction = ReactionType::Unicode(BABY_EMOJIS[emoji_index].to_string());
                    if let Err(why) = sent_msg.react(&ctx.http, reaction).await {
                        println!("Error adding reaction: {why:?}");
                    }
                }
                Err(why) => {
                    println!("Error sending image: {why:?}");
                }
            }
        }
        Err(why) => {
            println!("Error loading image {:?}: {why:?}", chosen_path);
            send_message(msg, ctx, "Could not load the image.").await;
        }
    }
}

async fn create_poll(msg: &Message, ctx: &Context, raw_args: &str) {
    let parts: Vec<&str> = raw_args
        .split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() < 3 || parts.len() > 11 {
        send_message(
            msg,
            ctx,
            "Usage: `!poll Question? | Option 1 | Option 2` (between 2 and 10 options).",
        )
        .await;
        return;
    }

    let question = parts[0];
    let answers: Vec<CreatePollAnswer> = parts[1..]
        .iter()
        .map(|&option| CreatePollAnswer::new().text(option))
        .collect();

    let poll = CreatePoll::new()
        .question(question)
        .answers(answers)
        .duration(Duration::from_secs(60 * 60 * 24));

    let builder = CreateMessage::new().poll(poll);

    if let Err(why) = msg.channel_id.send_message(&ctx.http, builder).await {
        println!("Error sending poll: {why:?}");
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }

        let content = msg.content.trim();

        if content == "!ping" {
            send_message(&msg, &ctx, "Pong!").await;
        } else if let Some(_args) = content.strip_prefix("!baby") {
            send_baby(&msg, &ctx).await;
        } else if let Some(args) = content.strip_prefix("!poll") {
            create_poll(&msg, &ctx, args).await;
        } else if let Some(args) = content.strip_prefix("!quote") {
            // TODO: Quote of the Day
            send_quote(&msg, &ctx).await;
        }
    }

    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    dotenv().expect(".env file not found");
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
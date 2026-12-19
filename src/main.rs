use std::env;
use std::fs;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use chrono::Utc;
use dotenvy::dotenv;
use rand::random_range;

use serenity::all::ChannelId;
use serenity::async_trait;
use serenity::builder::{CreateAttachment, CreateMessage, CreatePoll, CreatePollAnswer};
use serenity::model::channel::{Message, ReactionType};
use serenity::model::gateway::Ready;
use serenity::prelude::*;

const BABY_EMOJIS: &[char] = &['🥹', '🥰', '👶', '🍼', '✨', '💖', '🧸', '😍'];

struct Handler;

pub async fn send_message(id: ChannelId , ctx: &Context, reply: &str) {
    if let Err(why) = id.say(&ctx.http, reply).await {
        println!("Error sending message: {why:?}");
    }
}

pub async fn quote_of_the_day(ctx: &Context) {
    // TODO: Change general chat id to bot chat id
    let channel_id: u64 = env::var("GENERAL_CHAT_ID")
        .expect("Expected GENERAL_CHAT_ID in .env")
        .trim()
        .parse()
        .expect("GENERAL_CHAT_ID must be a valid u64");
    // Update time_since_last_quote_of_day.txt
    let current_time = Utc::now().timestamp();
    let last_quote_time = fs::read_to_string("resources/last_quote_time.txt")
        .expect("Error: Last waking time cannot be determined.")
        .trim()
        .parse::<i64>()
        .expect("Error: Invalid timestamp in last_quote_time.txt");
    let period = (current_time - last_quote_time).abs();
    let day_len_s = 24 * 60 * 60; // 86,400 seconds
    let path = "resources/last_quote_time.txt";

    let mut quotes : Vec<String> = vec![];
    // check if exists at current path
    if let Ok(lines) = read_lines("resources/quotes/quotes.txt") {
        // consume the iterator, returns (optionally) a string
        for line in lines.map_while(Result::ok) {
            quotes.push(line);
        }
    }

    if quotes.is_empty() {
        println!("ERROR: Quotes file is empty!");
        return;
    }

    if period >= day_len_s {
        // Update last time since quote
        if let Err(why) = fs::write(path, current_time.to_string()) {
            println!("ERROR: Could not update {path}: {why:?}");
        }

        // Generate a random index i from 0 -> quotefile.txt.len() -1
        // Read input from file until index i
        // Call send_message to send the quote

        let idx: usize = random_range(0..=quotes.len() - 1);
        let mut reply = String::from("Time for another **Quote of the Day**!\n");
        reply.push_str(&quotes[idx]);

        send_message(ChannelId::new(channel_id), ctx, &reply).await;
    } else {
        println!("LOG: Duration does not exceed 24 hours. No new quote will be given.")
    }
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
    let entries = match fs::read_dir("resources/images") {
        Ok(entries) => entries,
        Err(why) => {
            println!("ERROR: Couldn't read resources directory: {why:?}");
            send_message(msg.channel_id, ctx, "Could not access the `resources` folder.").await;
            return;
        }
    };

    let images: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(is_image_file)
        .collect();

    if images.is_empty() {
        send_message(msg.channel_id, ctx, "No images found in `resources`.").await;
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
                        println!("ERROR: Failed to add reaction: {why:?}");
                    }
                }
                Err(why) => {
                    println!("ERROR: Failed to send image: {why:?}");
                }
            }
        }
        Err(why) => {
            println!("ERROR: Failed to load image {:?}: {why:?}", chosen_path);
            send_message(msg.channel_id, ctx, "Could not load the image.").await;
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
            msg.channel_id,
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
        println!("ERROR: Could not send poll: {why:?}");
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }

        let id = msg.channel_id;
        let content = msg.content.trim();

        if content.starts_with("!baby") {
            println!("Baby technology requested...");
            send_baby(&msg, &ctx).await;
            return;
        }

        // Everything below is restricted to GENERAL_CHAT_ID
        let general_id: u64 = env::var("GENERAL_CHAT_ID")
            .expect("Expected GENERAL_CHAT_ID in .env")
            .trim()
            .parse()
            .expect("GENERAL_CHAT_ID must be a valid u64");

        if id != ChannelId::new(general_id) {
            return;
        }

        if content == "!ping" {
            send_message(id, &ctx, "pong!").await;
        } else if content == "!bing" {
            send_message(id, &ctx, "bong! fuck ya life!").await;
        } else if let Some(args) = content.strip_prefix("!poll") {
            create_poll(&msg, &ctx, args).await;
        }
    }

async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);

        let current_time = Utc::now().timestamp();
        let last_time = fs::read_to_string("resources/last_time.txt")
            .expect("Error: Last waking time cannot be determined.")
            .trim()
            .parse::<i64>()
            .expect("Error: Invalid timestamp in last_time.txt");
        let period = (current_time - last_time).abs();
        // TODO: Make a log tier system and a log file output
        println!("Time since last boot: {period}");

        if let Err(why) = fs::write("resources/last_time.txt", current_time.to_string()) {
            println!("Error updating last_time.txt: {why:?}");
        }

        tokio::spawn(async move {
            loop {
                println!("Running check for quote of the day...");
                quote_of_the_day(&ctx).await;
                tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            }
        });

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
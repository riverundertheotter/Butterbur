use std::env;
use std::time::Duration;
use dotenvy::dotenv;

use serenity::async_trait;
use serenity::builder::{CreateMessage, CreatePoll, CreatePollAnswer};
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

struct Handler;

pub async fn send_message(msg: &Message, ctx: &Context, reply: &str) {
    if let Err(why) = msg.channel_id.say(&ctx.http, reply).await {
        println!("Error sending message: {why:?}");
    }
}

async fn create_poll(msg: &Message, ctx: &Context, raw_args: &str) {
    // Expected format: !poll Question? | Option 1 | Option 2
    let parts: Vec<&str> = raw_args
        .split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    // Discord requires a question and 2 to 10 answers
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
        .duration(Duration::from_secs(60 * 60 * 24)); // 24 hours (max 32 days in Discord)

    let builder = CreateMessage::new().poll(poll);

    if let Err(why) = msg.channel_id.send_message(&ctx.http, builder).await {
        println!("Error sending poll: {why:?}");
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        // Ignore messages from bots (including itself)
        if msg.author.bot {
            return;
        }

        let content = msg.content.trim();

        if content == "!ping" {
            send_message(&msg, &ctx, "Pong!").await;
        } else if let Some(args) = content.strip_prefix("!poll") {
            create_poll(&msg, &ctx, args).await;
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
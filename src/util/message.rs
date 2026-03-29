use serde_json::Value;

use crate::types::message::{
    ContentBlock, ContentBlockDelta, Message, MessageInput, MessageStreamEvent,
};

pub type MessageEvent = MessageStreamEvent;

#[derive(Debug, thiserror::Error)]
pub enum MessageAccumulatorError {
    #[error("accumulate: no message_start event received")]
    MissingMessageStart,
    #[error("received event of type {event_type} but there was no content block")]
    MissingContentBlock { event_type: &'static str },
    #[error("could not serialize accumulated input json: {source}")]
    SerializeInputJson {
        #[source]
        source: serde_json::Error,
    },
    #[error("could not parse accumulated input json: {source}")]
    ParseInputJson {
        #[source]
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MessageAccumulator {
    message: Option<Message>,
    pending_input_json: Vec<Option<String>>,
}

impl MessageAccumulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn message(&self) -> Option<&Message> {
        self.message.as_ref()
    }

    pub fn into_message(self) -> Option<Message> {
        self.message
    }

    pub fn accumulate(&mut self, event: MessageEvent) -> Result<(), MessageAccumulatorError> {
        match event {
            MessageEvent::MessageStart { message } => {
                self.pending_input_json = vec![None; message.content.len()];
                self.message = Some(message);
            }
            MessageEvent::MessageDelta { delta, usage } => {
                let message = self.message_mut()?;
                message.stop_reason = delta.stop_reason;
                message.stop_sequence = delta.stop_sequence;
                message.usage.output_tokens = usage.output_tokens;
            }
            MessageEvent::ContentBlockStart { content_block, .. } => {
                let message = self.message_mut()?;
                message.content.push(content_block);
                self.pending_input_json.push(None);
            }
            MessageEvent::ContentBlockDelta { delta, .. } => {
                let index = self.last_block_index("content_block_delta")?;
                self.apply_delta(index, delta)?;
            }
            MessageEvent::ContentBlockStop { .. } => {
                let index = self.last_block_index("content_block_stop")?;
                self.finalize_input_json(index)?;
            }
            MessageEvent::MessageStop => {
                for index in 0..self.pending_input_json.len() {
                    self.finalize_input_json(index)?;
                }
            }
            MessageEvent::Ping | MessageEvent::Error { .. } | MessageEvent::Unknown => {}
        }

        Ok(())
    }

    pub fn to_param(&self) -> Result<MessageInput, MessageAccumulatorError> {
        let message = self
            .message
            .as_ref()
            .ok_or(MessageAccumulatorError::MissingMessageStart)?;
        Ok(message_to_param(message))
    }

    fn message_mut(&mut self) -> Result<&mut Message, MessageAccumulatorError> {
        self.message
            .as_mut()
            .ok_or(MessageAccumulatorError::MissingMessageStart)
    }

    fn last_block_index(&self, event_type: &'static str) -> Result<usize, MessageAccumulatorError> {
        let message = self
            .message
            .as_ref()
            .ok_or(MessageAccumulatorError::MissingMessageStart)?;
        if message.content.is_empty() {
            return Err(MessageAccumulatorError::MissingContentBlock { event_type });
        }
        Ok(message.content.len() - 1)
    }

    fn block_mut(&mut self, index: usize) -> Option<&mut ContentBlock> {
        self.message
            .as_mut()
            .and_then(|message| message.content.get_mut(index))
    }

    fn apply_delta(
        &mut self,
        index: usize,
        delta: ContentBlockDelta,
    ) -> Result<(), MessageAccumulatorError> {
        match delta {
            ContentBlockDelta::TextDelta { text } => {
                if let Some(ContentBlock::Text {
                    text: existing_text,
                    ..
                }) = self.block_mut(index)
                {
                    existing_text.push_str(&text);
                }
            }
            ContentBlockDelta::InputJsonDelta { partial_json } => {
                self.apply_input_json_delta(index, &partial_json)?;
            }
            ContentBlockDelta::CitationsDelta { citation } => {
                if let Some(ContentBlock::Text { citations, .. }) = self.block_mut(index) {
                    citations.push(citation);
                }
            }
            ContentBlockDelta::ThinkingDelta { thinking } => {
                if let Some(ContentBlock::Thinking {
                    thinking: existing_thinking,
                    ..
                }) = self.block_mut(index)
                {
                    existing_thinking.push_str(&thinking);
                }
            }
            ContentBlockDelta::SignatureDelta { signature } => {
                if let Some(ContentBlock::Thinking {
                    signature: existing_signature,
                    ..
                }) = self.block_mut(index)
                {
                    if let Some(current) = existing_signature {
                        current.push_str(&signature);
                    } else {
                        *existing_signature = Some(signature);
                    }
                }
            }
            ContentBlockDelta::Unknown => {}
        }

        Ok(())
    }

    fn apply_input_json_delta(
        &mut self,
        index: usize,
        partial_json: &str,
    ) -> Result<(), MessageAccumulatorError> {
        if partial_json.is_empty() {
            return Ok(());
        }

        if self
            .pending_input_json
            .get(index)
            .and_then(|slot| slot.as_ref())
            .is_some()
        {
            let slot = self.pending_input_json.get_mut(index).ok_or(
                MessageAccumulatorError::MissingContentBlock {
                    event_type: "content_block_delta",
                },
            )?;
            if let Some(buffer) = slot {
                buffer.push_str(partial_json);
            }
            return Ok(());
        }

        let existing = match self.block_mut(index) {
            Some(ContentBlock::ToolUse { input, .. })
            | Some(ContentBlock::ServerToolUse { input, .. }) => serde_json::to_string(input)
                .map_err(|source| MessageAccumulatorError::SerializeInputJson { source })?,
            _ => return Ok(()),
        };

        let mut next = if existing == "{}" {
            String::new()
        } else {
            existing
        };
        next.push_str(partial_json);
        let slot = self.pending_input_json.get_mut(index).ok_or(
            MessageAccumulatorError::MissingContentBlock {
                event_type: "content_block_delta",
            },
        )?;
        *slot = Some(next);

        Ok(())
    }

    fn finalize_input_json(&mut self, index: usize) -> Result<(), MessageAccumulatorError> {
        let partial_json = match self.pending_input_json.get_mut(index) {
            Some(slot) => slot.take(),
            None => None,
        };

        let Some(partial_json) = partial_json else {
            return Ok(());
        };

        let parsed: Value = serde_json::from_str(&partial_json)
            .map_err(|source| MessageAccumulatorError::ParseInputJson { source })?;

        if let Some(ContentBlock::ToolUse { input, .. })
        | Some(ContentBlock::ServerToolUse { input, .. }) = self.block_mut(index)
        {
            *input = parsed;
        }

        Ok(())
    }
}

pub fn message_to_param(message: &Message) -> MessageInput {
    MessageInput {
        role: message.role.clone(),
        content: message.content.iter().map(content_block_to_param).collect(),
    }
}

pub fn content_block_to_param(content_block: &ContentBlock) -> ContentBlock {
    content_block.clone()
}

impl Message {
    pub fn to_param(&self) -> MessageInput {
        message_to_param(self)
    }
}

impl ContentBlock {
    pub fn to_param(&self) -> ContentBlock {
        content_block_to_param(self)
    }
}

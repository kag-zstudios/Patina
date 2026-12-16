//! Discord's collapsed blocked messages: a run of messages from people
//! you've blocked shows as one "N blocked messages — Show messages" row
//! until it's opened. (The NoBlockedMessages plugin hides them outright
//! instead; see `message_list`.)

use crate::app::Patina;
use discord::model::{Id, Message};
use eframe::egui::{self, pos2, vec2, Align2, CursorIcon, FontId, Sense, Stroke, Ui};
use std::collections::{HashMap, HashSet};

/// Each blocked message's run: the run's first message and how many it has.
/// A run is consecutive messages that are all `blocked`.
pub fn blocked_runs<'a>(list: impl IntoIterator<Item = &'a Message>, blocked: impl Fn(&Message) -> bool) -> HashMap<Id, (Id, usize)> {
    let mut out = HashMap::new();
    let mut run: Vec<Id> = Vec::new();
    fn flush(run: &mut Vec<Id>, out: &mut HashMap<Id, (Id, usize)>) {
        if let Some(&head) = run.first() {
            for id in run.iter() {
                out.insert(*id, (head, run.len()));
            }
        }
        run.clear();
    }
    for m in list {
        if blocked(m) {
            run.push(m.id);
        } else {
            flush(&mut run, &mut out);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// The runs opened with "Show messages" (their first message), in the
/// context's memory.
fn open_id() -> egui::Id {
    egui::Id::new("blocked_runs_open")
}

pub fn is_open(ctx: &egui::Context, head: Id) -> bool {
    ctx.data(|d| d.get_temp::<HashSet<Id>>(open_id())).is_some_and(|s| s.contains(&head))
}

impl Patina {
    /// The row for a run of `n` blocked messages; a click on "Show / Hide
    /// message(s)" opens or closes it.
    pub(super) fn blocked_bar(&self, ui: &mut Ui, head: Id, n: usize, open: bool) {
        let t = &self.theme;
        let count = if n == 1 { crate::i18n::tr("1 blocked message").to_string() } else { crate::i18n::trf("{count} blocked messages", &[("count", &n)]) };
        let action = crate::i18n::tr(match (open, n == 1) {
            (false, true) => "Show message",
            (false, false) => "Show messages",
            (true, true) => "Hide message",
            (true, false) => "Hide messages",
        });
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let p = ui.painter();
        // Discord's blocked icon (a struck-through circle) in the avatar column.
        let c = pos2(rect.left() + 36.0, rect.center().y);
        p.circle_stroke(c, 7.0, Stroke::new(1.5_f32, t.text_muted));
        p.line_segment([c + vec2(-4.9, -4.9), c + vec2(4.9, 4.9)], Stroke::new(1.5_f32, t.text_muted));
        let font = FontId::proportional(14.0);
        let lead = p.text(pos2(rect.left() + 72.0, rect.center().y), Align2::LEFT_CENTER, format!("{count} — "), font.clone(), t.text_muted);
        let g = p.layout_no_wrap(action.to_string(), font, t.text_link);
        let link = egui::Rect::from_min_size(pos2(lead.right(), rect.center().y - g.size().y / 2.0), g.size());
        let resp = ui.interact(link, egui::Id::new(("blocked_bar", head.0)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().galley(link.min, g, t.text_link);
        if resp.hovered() {
            ui.painter().hline(link.x_range(), link.bottom() - 1.0, Stroke::new(1.0_f32, t.text_link));
        }
        if resp.clicked() {
            ui.ctx().data_mut(|d| {
                let set = d.get_temp_mut_or_default::<HashSet<Id>>(open_id());
                if !set.remove(&head) {
                    set.insert(head);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::blocked_runs;
    use discord::model::{Id, Message, User};

    fn msg(id: u64, author: u64) -> Message {
        Message { id: Id(id), author: User { id: Id(author), ..Default::default() }, ..Default::default() }
    }

    #[test]
    fn consecutive_blocked_messages_collapse_together() {
        let list = [msg(1, 9), msg(2, 9), msg(3, 1), msg(4, 9), msg(5, 8), msg(6, 9)];
        let runs = blocked_runs(&list, |m| m.author.id != Id(1));
        assert_eq!(runs.get(&Id(1)), Some(&(Id(1), 2)));
        assert_eq!(runs.get(&Id(2)), Some(&(Id(1), 2)));
        assert_eq!(runs.get(&Id(3)), None);
        assert_eq!(runs.get(&Id(4)), Some(&(Id(4), 3)));
        assert_eq!(runs.get(&Id(6)), Some(&(Id(4), 3)));
        assert!(blocked_runs(&list, |_| false).is_empty());
    }
}

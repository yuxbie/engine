//! Collision groups (`PhysicsService`): up to 32 named groups, "Default" is id 0.

use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct CollisionGroups {
    names: Vec<Option<String>>,
    non_collidable: HashSet<(u32, u32)>,
    limit: usize,
    version: u64,
}

fn key(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

impl CollisionGroups {
    pub fn new(default_name: &str, limit: usize) -> Self {
        Self {
            names: vec![Some(default_name.to_owned())],
            non_collidable: HashSet::new(),
            limit: limit.min(32),
            version: 0,
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn id_of(&self, name: &str) -> Option<u32> {
        self.names
            .iter()
            .position(|n| n.as_deref() == Some(name))
            .map(|i| i as u32)
    }

    pub fn name_of(&self, id: u32) -> Option<&str> {
        self.names.get(id as usize)?.as_deref()
    }

    pub fn registered(&self) -> impl Iterator<Item = (u32, &str)> {
        self.names
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((i as u32, n.as_deref()?)))
    }

    pub fn register(&mut self, name: &str) -> Result<u32, String> {
        if self.id_of(name).is_some() {
            return Err(format!("{name} is already a registered collision group."));
        }
        let slot = self.names.iter().position(Option::is_none);
        let id = match slot {
            Some(i) => i,
            None if self.names.len() < self.limit => {
                self.names.push(None);
                self.names.len() - 1
            }
            None => {
                return Err(format!(
                    "You can only have {} collision groups. {name} was not registered.",
                    self.limit
                ))
            }
        };
        self.names[id] = Some(name.to_owned());
        self.version += 1;
        Ok(id as u32)
    }

    pub fn unregister(&mut self, name: &str) -> Result<(), String> {
        let id = self
            .id_of(name)
            .ok_or_else(|| format!("{name} is not a valid collision group name."))?;
        if id == 0 {
            return Err("Cannot unregister the default collision group.".into());
        }
        self.names[id as usize] = None;
        self.non_collidable.retain(|(a, b)| *a != id && *b != id);
        self.version += 1;
        Ok(())
    }

    pub fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        let id = self
            .id_of(from)
            .ok_or_else(|| format!("{from} is not a valid collision group name."))?;
        if self.id_of(to).is_some() {
            return Err(format!("{to} is already a registered collision group."));
        }
        self.names[id as usize] = Some(to.to_owned());
        self.version += 1;
        Ok(())
    }

    pub fn set_collidable(&mut self, a: &str, b: &str, collidable: bool) -> Result<(), String> {
        let ia = self
            .id_of(a)
            .ok_or_else(|| format!("{a} is not a valid collision group name."))?;
        let ib = self
            .id_of(b)
            .ok_or_else(|| format!("{b} is not a valid collision group name."))?;
        if collidable {
            self.non_collidable.remove(&key(ia, ib));
        } else {
            self.non_collidable.insert(key(ia, ib));
        }
        self.version += 1;
        Ok(())
    }

    pub fn collidable(&self, a: u32, b: u32) -> bool {
        !self.non_collidable.contains(&key(a, b))
    }

    /// Bitmask of every registered group that collides with `id`.
    pub fn filter_mask(&self, id: u32) -> u32 {
        self.registered()
            .filter(|(other, _)| self.collidable(id, *other))
            .fold(0u32, |m, (other, _)| m | (1 << other))
    }

    /// Unknown names fall back to the default group, like an unregistered `CollisionGroup` string.
    pub fn id_or_default(&self, name: &str) -> u32 {
        self.id_of(name).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_limit_and_collidable() {
        let mut g = CollisionGroups::new("Default", 3);
        let a = g.register("A").unwrap();
        let b = g.register("B").unwrap();
        assert!(g.register("C").is_err());
        assert!(g.register("A").is_err());
        assert!(g.collidable(a, b));
        g.set_collidable("A", "B", false).unwrap();
        assert!(!g.collidable(b, a));
        assert_eq!(g.filter_mask(a) & (1 << b), 0);
        g.unregister("A").unwrap();
        assert!(g.collidable(a, b));
        assert!(g.register("C").is_ok());
    }
}

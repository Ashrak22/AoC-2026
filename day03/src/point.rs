#[derive(Debug, Clone, Copy)]
pub struct Point {
    x: usize,
    y: usize,
    width: usize,
}

impl Point {
    pub(crate) fn new(x: isize, y: isize, width: isize) -> Option<Self> {
        if x > width || x < 0 {
            return None;
        } else if y > width || y < 0 {
            return None;
        } else {
            return Some(Self {
                x: x as usize,
                y: y as usize,
                width: width as usize,
            });
        }
    }

    pub(crate) fn index(&self) -> usize {
        return self.x + (self.width + 1) * self.y;
    }

    pub(crate) fn coords(&self) -> (isize, isize) {
        return (self.x as isize, self.y as isize);
    }
}

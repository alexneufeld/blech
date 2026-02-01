struct BoundBox {
    xmin: f32,
    xmax: f32,
    ymin: f32,
    ymax: f32,
    zmin: f32,
    zmax: f32,
}

impl BoundBox {
    fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32, zmin: f32, zmax: f32) -> Self {
        Self {xmin, xmax, ymin, ymax, zmin, zmax }
    }
}




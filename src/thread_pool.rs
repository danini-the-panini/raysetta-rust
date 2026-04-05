use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
};

use crate::{Tracer};

pub fn render_threaded(size: usize, tracer: &Tracer) {
    eprintln!("RUNNING ON {} CPUS", size);
    let (tx, rx) = mpsc::channel::<usize>();
    let (result_tx, result_rx) = mpsc::channel::<(usize, Vec<(u8, u8, u8)>)>();
    let rx = Arc::new(Mutex::new(rx));
    let result_tx = Arc::new(Mutex::new(result_tx));

    let mut image: Vec<(u8, u8, u8)> =
        vec![(0, 0, 0); tracer.width * tracer.height];

    write_image_header(tracer.width, tracer.height);

    thread::scope(|s| {
        for _ in 0..size {
            let rx = Arc::clone(&rx);
            let result_tx = Arc::clone(&result_tx);
            s.spawn(move || loop {
                let msg = rx.lock().unwrap().recv();

                match msg {
                    Ok(j) => {
                        let row: Vec<(u8, u8, u8)> = (0..tracer.width)
                            .into_iter()
                            .map(|i| tracer.call(i, j))
                            .collect();

                        result_tx
                            .lock()
                            .unwrap()
                            .send((j, row))
                            .expect("Failed to send pixel");
                    }
                    Err(_) => {
                        break;
                    }
                }
            });
        }

        for j in 0..tracer.height {
            tx.send(j).expect("Failed to send pixel");
        }

        drop(tx);

        for j in 0..tracer.height {
            eprint!(
                "\rProgress: {}% ",
                (((j as f64) / (tracer.height as f64)) * 100.0) as u8
            );
            let (j, row) = result_rx.recv().expect("Failed to receive pixel");
            let row_start = j * tracer.width;
            image[row_start..row_start + tracer.width].copy_from_slice(&row);
        }

        drop(result_rx);
    });

    eprintln!("\rDone.                   ");

    for color in image {
        write_pixel(color);
    }
}

pub fn render_unthreaded(tracer: &Tracer) {
    write_image_header(tracer.width, tracer.height);

    for j in 0..tracer.height {
        for i in 0..tracer.width {
            eprint!(
                "\rProgress: {}% ",
                (((j as f64) / (tracer.height as f64)) * 100.0) as u8
            );
            write_pixel(tracer.call(i, j));
        }
    }

    eprintln!("\rDone.                   ");
}

fn write_image_header(width: usize, height: usize) {
    println!("P3\n{} {}\n255", width, height);
}

fn write_pixel(color: (u8, u8, u8)) {
    println!("{} {} {}", color.0, color.1, color.2);
}


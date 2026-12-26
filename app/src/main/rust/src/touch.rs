//! Módulo de Gestión Táctil para IA Rebellion (Inspirado en Final Mission NES)
//! Arquitectura 100% Nativa sin botones virtuales en pantalla:
//! - Primer dedo (dedo de movimiento - `primary_id`): Arrastre relativo 1:1 de Jugador.java (sin tapar el personaje).
//!   NO cambia nunca la dirección del personaje ni activa jamás el ataque especial, garantizando desplazamientos limpios.
//!   Si se cambia de dedo para mover, el nuevo dedo asume el movimiento suavemente y el otro pasa a ser el dedo libre.
//! - Segundo dedo (dedo libre - `secondary_id` - Exclusión Mutua):
//!   * Modo Satélites: Al mantener y arrastrar en 360°, bloquea y orienta los satélites sin cambiar la dirección del jugador.
//!   * Cambio de Dirección (Flick): Deslizamiento horizontal rápido y recto hacia derecha o izquierda (< 0.35s).
//!   * Ataque Especial (Bomba EMP): Doble toque rápido sin arrastre (<= 0.45s entre toques cortos) exclusivamente con el dedo libre.

/// Umbral de desplazamiento desde el origen (16 px) a partir del cual el 2º dedo entra en arrastre satelital
/// y queda estrictamente excluido de disparar doble toque EMP.
const SECONDARY_DRAG_THRESHOLD_SQ: f32 = 256.0;
/// Duración máxima de un toque corto para doble toque EMP (segundos).
const SECONDARY_TAP_MAX_DURATION: f32 = 0.35;
/// Ventana cómoda entre dos toques cortos consecutivos del 2º dedo para activar Bomba EMP (segundos).
const DOUBLE_TAP_WINDOW_SECS: f32 = 0.45;
/// Duración máxima de un latigazo horizontal rápido (Flick 180°).
const FLICK_MAX_DURATION: f32 = 0.35;
/// Barrido angular acumulado (rad, ~25°) a partir del cual un gesto se considera órbita satelital y nunca Flick.
const ORBIT_SWEEP_THRESHOLD_RAD: f32 = 0.45;

#[derive(Clone, Debug)]
pub struct TouchControls {
    pub primary_id: i32,
    pub secondary_id: i32,

    // Algoritmo original exacto de Jugador.java (toquePresionado / toqueDeslizando)
    pub delta_x_tactil: f32,
    pub delta_y_tactil: f32,
    pub touch_initialized: bool,

    // Coordenadas actuales de los dedos
    pub primary_x: f32,
    pub primary_y: f32,
    pub secondary_x: f32,
    pub secondary_y: f32,

    // Estado del segundo dedo (dedo libre: satélites + dirección + doble toque de bomba)
    pub secondary_origin_x: f32,
    pub secondary_origin_y: f32,
    pub secondary_start_x: f32,
    pub secondary_start_y: f32,
    pub secondary_touch_time: f32,
    pub secondary_has_dragged: bool,
    secondary_path_len: f32,
    secondary_max_dy: f32,
    secondary_angle_sweep: f32,
    secondary_tap_gap: f32,

    pub touch_timer: f32,
    pub flick_facing: Option<bool>, // Some(true) = derecha, Some(false) = izquierda

    // Acciones de juego
    pub is_touching: bool,
    pub is_firing: bool,
    pub satellite_lock: bool,
    pub satellite_target_angle: Option<f32>,
    pub trigger_bomb: bool,

    // Temporizador entre toques rápidos del dedo libre (secondary_id) para Bomba EMP
    pub time_since_last_tap: f32,
}

impl Default for TouchControls {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchControls {
    pub fn new() -> Self {
        Self {
            primary_id: -1,
            secondary_id: -1,
            delta_x_tactil: 0.0,
            delta_y_tactil: 0.0,
            touch_initialized: false,
            primary_x: 0.0,
            primary_y: 0.0,
            secondary_x: 0.0,
            secondary_y: 0.0,
            secondary_origin_x: 0.0,
            secondary_origin_y: 0.0,
            secondary_start_x: 0.0,
            secondary_start_y: 0.0,
            secondary_touch_time: 0.0,
            secondary_has_dragged: false,
            secondary_path_len: 0.0,
            secondary_max_dy: 0.0,
            secondary_angle_sweep: 0.0,
            secondary_tap_gap: 10.0,
            touch_timer: 0.0,
            flick_facing: None,
            is_touching: false,
            is_firing: false,
            satellite_lock: false,
            satellite_target_angle: None,
            trigger_bomb: false,
            time_since_last_tap: 10.0,
        }
    }

    /// Limpia por completo el estado táctil para pausas, cambios de fase, cancelaciones
    /// del sistema o retorno al menú principal, evitando dedos fantasma o disparos residuales.
    pub fn reset(&mut self) {
        self.primary_id = -1;
        self.secondary_id = -1;
        self.delta_x_tactil = 0.0;
        self.delta_y_tactil = 0.0;
        self.touch_initialized = false;
        self.primary_x = 0.0;
        self.primary_y = 0.0;
        self.secondary_x = 0.0;
        self.secondary_y = 0.0;
        self.secondary_origin_x = 0.0;
        self.secondary_origin_y = 0.0;
        self.secondary_start_x = 0.0;
        self.secondary_start_y = 0.0;
        self.secondary_touch_time = 0.0;
        self.secondary_has_dragged = false;
        self.secondary_path_len = 0.0;
        self.secondary_max_dy = 0.0;
        self.secondary_angle_sweep = 0.0;
        self.secondary_tap_gap = 10.0;
        self.touch_timer = 0.0;
        self.flick_facing = None;
        self.is_touching = false;
        self.is_firing = false;
        self.satellite_lock = false;
        self.satellite_target_angle = None;
        self.trigger_bomb = false;
        self.time_since_last_tap = 10.0;
    }

    pub fn update(&mut self, dt: f32) {
        self.touch_timer += dt;
        self.time_since_last_tap += dt;
        self.flick_facing = None;

        if self.secondary_id != -1 {
            self.secondary_touch_time += dt;
        }
    }

    /// Evento toquePresionado (AMOTION_EVENT_ACTION_DOWN / POINTER_DOWN)
    pub fn on_touch_down(&mut self, id: i32, x: f32, y: f32, px: f32, py: f32) {
        if self.primary_id == -1 {
            // Dedo de movimiento: NUNCA activa el ataque especial (Bomba EMP) ni cambia dirección
            self.primary_id = id;
            self.primary_x = x;
            self.primary_y = y;

            // Algoritmo exacto de Jugador.java:
            // deltaXTactil = xPantalla - this.x;
            // deltaYTactil = yPantalla - this.y;
            self.delta_x_tactil = x - px;
            self.delta_y_tactil = y - py;
            self.touch_initialized = true;

            self.is_touching = true;
            self.is_firing = true;
            self.time_since_last_tap = 10.0;
            self.secondary_tap_gap = 10.0;
        } else if self.secondary_id == -1 && id != self.primary_id {
            // Segundo dedo detectado (dedo libre):
            // Encargado de orientar el personaje (flick), apuntar satélites (arrastre 360°)
            // y activar el ataque especial mediante doble toque rápido sin arrastre.
            self.secondary_id = id;
            self.secondary_x = x;
            self.secondary_y = y;
            self.secondary_origin_x = x;
            self.secondary_origin_y = y;
            self.secondary_start_x = x;
            self.secondary_start_y = y;
            self.secondary_touch_time = 0.0;
            self.secondary_has_dragged = false;
            self.secondary_path_len = 0.0;
            self.secondary_max_dy = 0.0;
            self.secondary_angle_sweep = 0.0;
            // Capturar la brecha real desde el fin del toque anterior (robusto para dedos reales
            // incluso si el segundo toque se mantiene 100-200 ms antes de levantarse).
            self.secondary_tap_gap = self.time_since_last_tap;
        }
    }

    /// Evento toqueDeslizando (AMOTION_EVENT_ACTION_MOVE)
    pub fn on_touch_move(&mut self, id: i32, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.primary_id == id {
            self.primary_x = x;
            self.primary_y = y;
            self.is_touching = true;
            self.is_firing = true;

            // El dedo de movimiento SOLO desplaza al jugador por la pantalla.
            // NO evalúa gestos flick ni activa jamás el ataque especial.
            if self.touch_initialized {
                let new_x = x - self.delta_x_tactil;
                let new_y = y - self.delta_y_tactil;
                return Some((new_x, new_y));
            }
        } else if self.secondary_id == id {
            let prev_x = self.secondary_x;
            let prev_y = self.secondary_y;
            self.secondary_x = x;
            self.secondary_y = y;

            let step_dx = x - prev_x;
            let step_dy = y - prev_y;
            self.secondary_path_len += (step_dx * step_dx + step_dy * step_dy).sqrt();
            self.secondary_max_dy = self
                .secondary_max_dy
                .max((y - self.secondary_origin_y).abs());

            let origin_dx = x - self.secondary_origin_x;
            let origin_dy = y - self.secondary_origin_y;
            if origin_dx * origin_dx + origin_dy * origin_dy > SECONDARY_DRAG_THRESHOLD_SQ {
                self.secondary_has_dragged = true;
            }

            let mut dx = x - self.secondary_start_x;
            let mut dy = y - self.secondary_start_y;
            let dist_sq = dx * dx + dy * dy;

            // Control y apuntado de Satélites en 360 grados:
            // Al arrastrar más allá de la zona muerta de tap (16 px), orienta los satélites
            // en tiempo real hacia el ángulo del vector táctil.
            // IMPORTANTE: Durante on_touch_move NO se evalúa flick para garantizar
            // que girar satélites en círculos o a cualquier ángulo NUNCA cambie la dirección del jugador.
            if dist_sq > SECONDARY_DRAG_THRESHOLD_SQ {
                self.secondary_has_dragged = true;
                self.satellite_lock = true;

                // Clamping flotante para radio de 60px
                let dist = dist_sq.sqrt();
                let max_radius = 60.0;
                if dist > max_radius {
                    self.secondary_start_x = x - (dx / dist) * max_radius;
                    self.secondary_start_y = y - (dy / dist) * max_radius;
                    dx = x - self.secondary_start_x;
                    dy = y - self.secondary_start_y;
                }

                let new_angle = dy.atan2(dx);
                if let Some(prev_angle) = self.satellite_target_angle {
                    let diff = new_angle - prev_angle;
                    if diff.is_finite() {
                        let wrapped = (diff + std::f32::consts::PI)
                            .rem_euclid(std::f32::consts::TAU)
                            - std::f32::consts::PI;
                        self.secondary_angle_sweep += wrapped.abs();
                    }
                }
                self.satellite_target_angle = Some(new_angle);
            }
        }
        None
    }

    /// Evento toqueLevantado (AMOTION_EVENT_ACTION_UP / POINTER_UP)
    pub fn on_touch_up(&mut self, id: i32, x: f32, y: f32) {
        if self.primary_id == id {
            if self.secondary_id != -1 {
                // Cuando se cambia de dedo para movimiento:
                // El segundo dedo pasa a ser el nuevo dedo de movimiento (primary_id)
                // y el dedo que quedó libre será ahora el dedo libre (secondary_id) al tocar la pantalla.
                self.primary_id = self.secondary_id;
                self.primary_x = self.secondary_x;
                self.primary_y = self.secondary_y;
                self.secondary_id = -1;
                self.touch_initialized = false;
                self.satellite_lock = false;
                self.satellite_target_angle = None;
                self.secondary_has_dragged = false;
                self.secondary_touch_time = 0.0;
                self.secondary_path_len = 0.0;
                self.secondary_max_dy = 0.0;
                self.secondary_angle_sweep = 0.0;
                self.secondary_tap_gap = 10.0;
                self.time_since_last_tap = 10.0;
            } else {
                self.primary_id = -1;
                self.touch_initialized = false;
                self.is_touching = false;
                self.is_firing = false;
                self.satellite_lock = false;
                self.satellite_target_angle = None;
                self.secondary_has_dragged = false;
                self.secondary_tap_gap = 10.0;
                self.time_since_last_tap = 10.0;
            }
        } else if self.secondary_id == id {
            let final_step_dx = x - self.secondary_x;
            let final_step_dy = y - self.secondary_y;
            let final_path_len = self.secondary_path_len
                + (final_step_dx * final_step_dx + final_step_dy * final_step_dy).sqrt();
            let final_max_dy = self
                .secondary_max_dy
                .max((y - self.secondary_origin_y).abs());

            let total_dx = x - self.secondary_origin_x;
            let total_dy = y - self.secondary_origin_y;
            let total_dist_sq = total_dx * total_dx + total_dy * total_dy;
            let total_dist = total_dist_sq.sqrt();
            let touch_time = self.secondary_touch_time;

            // ==============================================================
            // ACCIONES EXCLUSIVAS DEL DEDO LIBRE (secondary_id) CON EXCLUSIÓN MUTUA:
            // 1. Doble toque corto sin arrastre (Bomba EMP):
            //    - `!secondary_has_dragged` (nunca abandonó la zona muerta de 16 px),
            //    - desplazamiento neto < 22 px y duración <= 0.35s,
            //    - separación entre toques <= 0.45s (y sin reset externo pendiente).
            // 2. Latigazo horizontal rápido y rectilíneo (Flick 180°):
            //    - duración < 0.35s, >= 25 px en X, sin barrido angular satelital,
            //      sin desviación vertical significativa y trayectoria recta.
            // 3. Arrastre satelital sostenido (>= 0.35s), órbita 360° o arrastre vertical/diagonal:
            //    - libera `satellite_lock` limpiamente sin disparar flick ni EMP.
            // ==============================================================
            let is_clean_short_tap = !self.secondary_has_dragged
                && total_dist_sq < 484.0
                && touch_time <= SECONDARY_TAP_MAX_DURATION;

            let is_clean_horizontal_flick = touch_time < FLICK_MAX_DURATION
                && self.secondary_angle_sweep <= ORBIT_SWEEP_THRESHOLD_RAD
                && total_dx.abs() >= 25.0
                && total_dx.abs() >= total_dy.abs() * 1.25
                && final_max_dy <= total_dx.abs() * 0.55
                && final_path_len <= total_dist * 1.30 + 8.0;

            if is_clean_short_tap {
                if self.secondary_tap_gap <= DOUBLE_TAP_WINDOW_SECS
                    && self.time_since_last_tap
                        <= DOUBLE_TAP_WINDOW_SECS + SECONDARY_TAP_MAX_DURATION
                {
                    self.trigger_bomb = true;
                    self.time_since_last_tap = 10.0;
                    self.secondary_tap_gap = 10.0;
                } else {
                    self.time_since_last_tap = 0.0;
                }
            } else if is_clean_horizontal_flick {
                self.flick_facing = Some(total_dx > 0.0);
                self.time_since_last_tap = 10.0;
                self.secondary_tap_gap = 10.0;
            } else {
                self.time_since_last_tap = 10.0;
                self.secondary_tap_gap = 10.0;
            }

            // Liberar estado del segundo dedo (dedo libre)
            self.secondary_id = -1;
            self.satellite_lock = false;
            self.satellite_target_angle = None;
            self.secondary_has_dragged = false;
            self.secondary_touch_time = 0.0;
            self.secondary_path_len = 0.0;
            self.secondary_max_dy = 0.0;
            self.secondary_angle_sweep = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primary_drag_1_to_1_with_offset() {
        let mut tc = TouchControls::new();
        // Jugador en (160, 270); primer dedo apoya con offset (+100, +50) sin taparlo
        tc.on_touch_down(1, 260.0, 320.0, 160.0, 270.0);
        assert_eq!(tc.primary_id, 1);
        assert!(tc.is_touching);
        assert!(tc.is_firing);
        assert!(tc.touch_initialized);

        // Desplazar dedo +50 en X y -30 en Y debe mover exactamente 1:1 al jugador
        let pos = tc.on_touch_move(1, 310.0, 290.0);
        assert_eq!(pos, Some((210.0, 240.0)));
        assert_eq!(tc.flick_facing, None);
        assert!(!tc.trigger_bomb);
        assert!(!tc.satellite_lock);

        // El 1er dedo NUNCA dispara EMP ni Flick al hacer toques rápidos o swipes
        tc.update(0.05);
        tc.on_touch_up(1, 410.0, 290.0);
        assert_eq!(tc.flick_facing, None);
        assert!(!tc.trigger_bomb);

        tc.update(0.10);
        tc.on_touch_down(1, 260.0, 320.0, 210.0, 240.0);
        tc.update(0.05);
        tc.on_touch_up(1, 260.0, 320.0);
        assert!(!tc.trigger_bomb);
        assert_eq!(tc.flick_facing, None);
    }

    #[test]
    fn test_flick_180_only_with_secondary_finger() {
        let mut tc = TouchControls::new();
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);

        // Latigazo rápido hacia la izquierda con 2º dedo
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.04);
        tc.on_touch_move(2, 660.0, 271.0);
        tc.update(0.04);
        tc.on_touch_up(2, 620.0, 272.0);
        assert_eq!(tc.flick_facing, Some(false));
        assert!(!tc.trigger_bomb);

        // El siguiente frame limpia flick_facing
        tc.update(0.016);
        assert_eq!(tc.flick_facing, None);

        // Latigazo rápido hacia la derecha con 2º dedo
        tc.on_touch_down(2, 620.0, 270.0, 150.0, 270.0);
        tc.update(0.04);
        tc.on_touch_move(2, 670.0, 270.0);
        tc.update(0.04);
        tc.on_touch_up(2, 710.0, 269.0);
        assert_eq!(tc.flick_facing, Some(true));
        assert!(!tc.trigger_bomb);
    }

    #[test]
    fn test_satellite_lock_360_strict_mutual_exclusion() {
        let mut tc = TouchControls::new();
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);

        // Barrido circular rápido en 360° (< 0.35s) terminando a la derecha del origen:
        // NUNCA debe disparar flick ni EMP al soltar.
        tc.on_touch_move(2, 745.0, 270.0); // 0 rad (derecha)
        assert!(tc.satellite_lock);
        assert!(tc.satellite_target_angle.unwrap().abs() < 0.05);
        assert_eq!(tc.flick_facing, None);

        tc.update(0.05);
        tc.on_touch_move(2, 700.0, 225.0); // arriba
        assert!(tc.satellite_lock);
        assert!(tc.satellite_target_angle.is_some());
        assert_eq!(tc.flick_facing, None);

        tc.update(0.05);
        tc.on_touch_move(2, 655.0, 270.0); // izquierda
        assert!(tc.satellite_lock);
        assert_eq!(tc.flick_facing, None);

        tc.update(0.05);
        tc.on_touch_move(2, 750.0, 270.0); // vuelve hacia la derecha del origen
        tc.update(0.05);
        tc.on_touch_up(2, 750.0, 270.0);
        assert_eq!(tc.flick_facing, None);
        assert!(!tc.trigger_bomb);
        assert!(!tc.satellite_lock);
        assert_eq!(tc.satellite_target_angle, None);

        // Arrastre sostenido (>= 0.40s) en línea recta horizontal tampoco dispara flick
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.on_touch_move(2, 750.0, 270.0);
        assert!(tc.satellite_lock);
        tc.update(0.42);
        tc.on_touch_up(2, 750.0, 270.0);
        assert_eq!(tc.flick_facing, None);
        assert!(!tc.trigger_bomb);
        assert!(!tc.satellite_lock);
    }

    #[test]
    fn test_double_tap_emp_secondary_only() {
        let mut tc = TouchControls::new();
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);

        // 1er toque corto del 2º dedo (con ligero temblor realista de 8 px)
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.08);
        tc.on_touch_move(2, 706.0, 275.0);
        tc.on_touch_up(2, 706.0, 275.0);
        assert!(!tc.trigger_bomb);
        assert_eq!(tc.flick_facing, None);

        // Pausa cómoda de 0.38s (<= 0.45s) + 2º toque corto de 0.12s con ligero temblor
        tc.update(0.38);
        tc.on_touch_down(2, 704.0, 272.0, 150.0, 270.0);
        tc.update(0.12);
        tc.on_touch_move(2, 709.0, 268.0);
        tc.on_touch_up(2, 709.0, 268.0);
        assert!(tc.trigger_bomb);
        assert_eq!(tc.flick_facing, None);

        // Limpiar y comprobar que un arrastre con retorno al origen NO cuenta como toque EMP
        tc.trigger_bomb = false;
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.06);
        tc.on_touch_up(2, 700.0, 270.0); // toque 1 válido
        tc.update(0.15);
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.on_touch_move(2, 700.0, 220.0); // arrastre de 50 px
        tc.on_touch_move(2, 700.0, 270.0); // regresa al origen
        tc.update(0.08);
        tc.on_touch_up(2, 700.0, 270.0);
        assert!(!tc.trigger_bomb);

        // Pausa mayor a 0.45s entre dos toques cortos NO dispara EMP
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.06);
        tc.on_touch_up(2, 700.0, 270.0);
        tc.update(0.55);
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.06);
        tc.on_touch_up(2, 700.0, 270.0);
        assert!(!tc.trigger_bomb);
    }

    #[test]
    fn test_secondary_promotion_to_primary_handoff() {
        let mut tc = TouchControls::new();
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);
        tc.on_touch_down(2, 700.0, 300.0, 150.0, 270.0);
        tc.on_touch_move(2, 740.0, 300.0);
        assert!(tc.satellite_lock);

        // Levantar el 1er dedo: el 2º dedo asciende limpiamente a primario sin saltos
        tc.on_touch_up(1, 200.0, 270.0);
        assert_eq!(tc.primary_id, 2);
        assert_eq!(tc.secondary_id, -1);
        assert!(!tc.touch_initialized);
        assert!(tc.is_touching);
        assert!(tc.is_firing);
        assert!(!tc.satellite_lock);
        assert_eq!(tc.satellite_target_angle, None);

        // Re-anclaje del delta con la posición actual del jugador (como hace game.rs)
        tc.delta_x_tactil = tc.primary_x - 150.0;
        tc.delta_y_tactil = tc.primary_y - 270.0;
        tc.touch_initialized = true;

        let moved = tc.on_touch_move(2, 780.0, 280.0);
        assert_eq!(moved, Some((190.0, 250.0)));

        // El antiguo dedo 1 ahora puede volver como dedo libre (secondary_id)
        tc.on_touch_down(1, 300.0, 200.0, 190.0, 250.0);
        assert_eq!(tc.secondary_id, 1);
    }

    #[test]
    fn test_reset_clears_all_state() {
        let mut tc = TouchControls::new();
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.on_touch_move(2, 750.0, 270.0);
        tc.trigger_bomb = true;
        tc.flick_facing = Some(true);
        tc.time_since_last_tap = 0.05;

        tc.reset();

        assert_eq!(tc.primary_id, -1);
        assert_eq!(tc.secondary_id, -1);
        assert!(!tc.is_touching);
        assert!(!tc.is_firing);
        assert!(!tc.touch_initialized);
        assert!(!tc.satellite_lock);
        assert_eq!(tc.satellite_target_angle, None);
        assert!(!tc.trigger_bomb);
        assert!(!tc.secondary_has_dragged);
        assert_eq!(tc.flick_facing, None);
        assert!(tc.time_since_last_tap >= 10.0);

        // Tras reset(), un único toque con el 2º dedo no debe disparar EMP por historial previo
        tc.on_touch_down(1, 200.0, 270.0, 150.0, 270.0);
        tc.on_touch_down(2, 700.0, 270.0, 150.0, 270.0);
        tc.update(0.05);
        tc.on_touch_up(2, 700.0, 270.0);
        assert!(!tc.trigger_bomb);
    }
}

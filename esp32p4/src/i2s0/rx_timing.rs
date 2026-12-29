#[doc = "Register `RX_TIMING` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_TIMING` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The delay mode of I2S Rx SD input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DELAY_MODE {
    #[doc = "0: Output without delay."]
    Bypass      = 0,
    #[doc = "1: Delayed by rising edge of I2S clock."]
    RisingEdge  = 1,
    #[doc = "2: Delayed by falling edge of I2S clock."]
    FallingEdge = 2,
}
impl From<DELAY_MODE> for u8 {
    #[inline(always)]
    fn from(variant: DELAY_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DELAY_MODE {
    type Ux = u8;
}
impl crate::IsEnum for DELAY_MODE {}
impl crate::FieldReader<DELAY_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<DELAY_MODE> {
        match self.bits {
            0 => Some(DELAY_MODE::Bypass),
            1 => Some(DELAY_MODE::RisingEdge),
            2 => Some(DELAY_MODE::FallingEdge),
            _ => None,
        }
    }
    #[doc = "Output without delay."]
    #[inline(always)]
    pub fn is_bypass(&self) -> bool {
        *self == DELAY_MODE::Bypass
    }
    #[doc = "Delayed by rising edge of I2S clock."]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == DELAY_MODE::RisingEdge
    }
    #[doc = "Delayed by falling edge of I2S clock."]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == DELAY_MODE::FallingEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DELAY_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Output without delay."]
    #[inline(always)]
    pub fn bypass(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::Bypass)
    }
    #[doc = "Delayed by rising edge of I2S clock."]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::RisingEdge)
    }
    #[doc = "Delayed by falling edge of I2S clock."]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::FallingEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The delay mode of I2S Rx SD input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - The delay mode of I2S Rx SD1 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd1_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:9 - The delay mode of I2S Rx SD2 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd2_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - The delay mode of I2S Rx SD3 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd3_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 16:17 - The delay mode of I2S Rx WS output signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_ws_out_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:21 - The delay mode of I2S Rx BCK output signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_bck_out_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:25 - The delay mode of I2S Rx WS input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_ws_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 28:29 - The delay mode of I2S Rx BCK input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_bck_in_dm(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - The delay mode of I2S Rx SD input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - The delay mode of I2S Rx SD1 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd1_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 4)
    }
    #[doc = "Bits 8:9 - The delay mode of I2S Rx SD2 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd2_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 8)
    }
    #[doc = "Bits 12:13 - The delay mode of I2S Rx SD3 input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_sd3_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 12)
    }
    #[doc = "Bits 16:17 - The delay mode of I2S Rx WS output signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_ws_out_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 16)
    }
    #[doc = "Bits 20:21 - The delay mode of I2S Rx BCK output signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_bck_out_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 20)
    }
    #[doc = "Bits 24:25 - The delay mode of I2S Rx WS input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_ws_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 24)
    }
    #[doc = "Bits 28:29 - The delay mode of I2S Rx BCK input signal. 0: bypass. 1: delay by pos edge. 2: delay by neg edge. 3: not used."]
    #[inline(always)]
    pub fn rx_bck_in_dm(&mut self) -> crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, RX_TIMING_SPEC, 2, DELAY_MODE>>::new(self, 28)
    }
}
#[doc = "`RX_TIMING` register"]
pub struct RX_TIMING_SPEC;
unsafe impl crate::RegisterSpec for RX_TIMING_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

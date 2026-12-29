#[doc = "Register `CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "SAR clock divider\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TRIGGER_MODE {
    #[doc = "0: Triggering disabled; no sampling start pulses generated."]
    Off  = 0,
    #[doc = "1: Periodic automatic trigger from internal timer."]
    Scan = 1,
    #[doc = "2: One-shot software trigger via SAR1_TRIGGER_START."]
    Sw   = 2,
    #[doc = "3: Triggered by ETM signal etm_sar1_trigger."]
    Etm  = 3,
}
impl From<TRIGGER_MODE> for u8 {
    #[inline(always)]
    fn from(variant: TRIGGER_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TRIGGER_MODE {
    type Ux = u8;
}
impl crate::IsEnum for TRIGGER_MODE {}
impl crate::FieldReader<TRIGGER_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TRIGGER_MODE {
        match self.bits {
            0 => TRIGGER_MODE::Off,
            1 => TRIGGER_MODE::Scan,
            2 => TRIGGER_MODE::Sw,
            3 => TRIGGER_MODE::Etm,
            _ => unreachable!(),
        }
    }
    #[doc = "Triggering disabled; no sampling start pulses generated."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == TRIGGER_MODE::Off
    }
    #[doc = "Periodic automatic trigger from internal timer."]
    #[inline(always)]
    pub fn is_scan(&self) -> bool {
        *self == TRIGGER_MODE::Scan
    }
    #[doc = "One-shot software trigger via SAR1_TRIGGER_START."]
    #[inline(always)]
    pub fn is_sw(&self) -> bool {
        *self == TRIGGER_MODE::Sw
    }
    #[doc = "Triggered by ETM signal etm_sar1_trigger."]
    #[inline(always)]
    pub fn is_etm(&self) -> bool {
        *self == TRIGGER_MODE::Etm
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TRIGGER_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Triggering disabled; no sampling start pulses generated."]
    #[inline(always)]
    pub fn off(self) -> &'a mut REG::W {
        self.variant(TRIGGER_MODE::Off)
    }
    #[doc = "Periodic automatic trigger from internal timer."]
    #[inline(always)]
    pub fn scan(self) -> &'a mut REG::W {
        self.variant(TRIGGER_MODE::Scan)
    }
    #[doc = "One-shot software trigger via SAR1_TRIGGER_START."]
    #[inline(always)]
    pub fn sw(self) -> &'a mut REG::W {
        self.variant(TRIGGER_MODE::Sw)
    }
    #[doc = "Triggered by ETM signal etm_sar1_trigger."]
    #[inline(always)]
    pub fn etm(self) -> &'a mut REG::W {
        self.variant(TRIGGER_MODE::Etm)
    }
}
#[doc = "force option to xpd sar1 blocks\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum POWER_FORCE {
    #[doc = "0: Automatic FSM power control (on when not IDLE, off in IDLE)."]
    Auto     = 0,
    #[doc = "2: Force SAR power off."]
    ForceOff = 2,
    #[doc = "3: Force SAR power on."]
    ForceOn  = 3,
}
impl From<POWER_FORCE> for u8 {
    #[inline(always)]
    fn from(variant: POWER_FORCE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for POWER_FORCE {
    type Ux = u8;
}
impl crate::IsEnum for POWER_FORCE {}
impl crate::FieldReader<POWER_FORCE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<POWER_FORCE> {
        match self.bits {
            0 => Some(POWER_FORCE::Auto),
            2 => Some(POWER_FORCE::ForceOff),
            3 => Some(POWER_FORCE::ForceOn),
            _ => None,
        }
    }
    #[doc = "Automatic FSM power control (on when not IDLE, off in IDLE)."]
    #[inline(always)]
    pub fn is_auto(&self) -> bool {
        *self == POWER_FORCE::Auto
    }
    #[doc = "Force SAR power off."]
    #[inline(always)]
    pub fn is_force_off(&self) -> bool {
        *self == POWER_FORCE::ForceOff
    }
    #[doc = "Force SAR power on."]
    #[inline(always)]
    pub fn is_force_on(&self) -> bool {
        *self == POWER_FORCE::ForceOn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, POWER_FORCE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Automatic FSM power control (on when not IDLE, off in IDLE)."]
    #[inline(always)]
    pub fn auto(self) -> &'a mut REG::W {
        self.variant(POWER_FORCE::Auto)
    }
    #[doc = "Force SAR power off."]
    #[inline(always)]
    pub fn force_off(self) -> &'a mut REG::W {
        self.variant(POWER_FORCE::ForceOff)
    }
    #[doc = "Force SAR power on."]
    #[inline(always)]
    pub fn force_on(self) -> &'a mut REG::W {
        self.variant(POWER_FORCE::ForceOn)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 2:3 - SAR clock divider"]
    #[inline(always)]
    pub fn sar1_trigger_mode(&self) -> crate::FieldReader<TRIGGER_MODE> {
        <crate::FieldReader<TRIGGER_MODE>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - 1: select meas start as table update 0:select mead done as table update"]
    #[inline(always)]
    pub fn sar1_patt_type(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn sar1_clk_pos_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn sar1_continue_mode_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&self) -> crate::FieldReader<POWER_FORCE> {
        <crate::FieldReader<POWER_FORCE>>::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn sar1_trigger_stop(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn sar1_trigger_start(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - SAR clock divider"]
    #[inline(always)]
    pub fn sar1_trigger_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, CTRL0_SPEC, 2, TRIGGER_MODE, crate::Safe> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 2, TRIGGER_MODE, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 4>>::new(self, 14)
    }
    #[doc = "Bit 22 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: select meas start as table update 0:select mead done as table update"]
    #[inline(always)]
    pub fn sar1_patt_type(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn sar1_clk_pos_sel(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn sar1_continue_mode_en(&mut self) -> crate::BitWriter<'_, CTRL0_SPEC> {
        <crate::BitWriter<'_, CTRL0_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&mut self) -> crate::FieldWriter<'_, CTRL0_SPEC, 2, POWER_FORCE> {
        <crate::FieldWriter<'_, CTRL0_SPEC, 2, POWER_FORCE>>::new(self, 26)
    }
}
#[doc = "`CTRL0` register"]
pub struct CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_c000;
}

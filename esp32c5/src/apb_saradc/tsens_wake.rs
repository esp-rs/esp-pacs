#[doc = "Register `TSENS_WAKE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSENS_WAKE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "reg_wakeup_mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WAKEUP_MODE {
    #[doc = "0: Absolute temperature threshold monitoring mode."]
    Absolute = 0,
    #[doc = "1: Temperature delta (change value) monitoring mode."]
    Delta    = 1,
}
impl From<WAKEUP_MODE> for bool {
    #[inline(always)]
    fn from(variant: WAKEUP_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<WAKEUP_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WAKEUP_MODE {
        match self.bits {
            false => WAKEUP_MODE::Absolute,
            true => WAKEUP_MODE::Delta,
        }
    }
    #[doc = "Absolute temperature threshold monitoring mode."]
    #[inline(always)]
    pub fn is_absolute(&self) -> bool {
        *self == WAKEUP_MODE::Absolute
    }
    #[doc = "Temperature delta (change value) monitoring mode."]
    #[inline(always)]
    pub fn is_delta(&self) -> bool {
        *self == WAKEUP_MODE::Delta
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, WAKEUP_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Absolute temperature threshold monitoring mode."]
    #[inline(always)]
    pub fn absolute(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::Absolute)
    }
    #[doc = "Temperature delta (change value) monitoring mode."]
    #[inline(always)]
    pub fn delta(self) -> &'a mut REG::W {
        self.variant(WAKEUP_MODE::Delta)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - reg_wakeup_th_low"]
    #[inline(always)]
    pub fn wakeup_th_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - reg_wakeup_th_high"]
    #[inline(always)]
    pub fn wakeup_th_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - reg_wakeup_over_upper_th"]
    #[inline(always)]
    pub fn wakeup_over_upper_th(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_wakeup_mode"]
    #[inline(always)]
    pub fn wakeup_mode(&self) -> crate::BitReader<WAKEUP_MODE> {
        <crate::BitReader<WAKEUP_MODE>>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - reg_wakeup_en"]
    #[inline(always)]
    pub fn wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - reg_wakeup_th_low"]
    #[inline(always)]
    pub fn wakeup_th_low(&mut self) -> crate::FieldWriter<'_, TSENS_WAKE_SPEC, 8> {
        <crate::FieldWriter<'_, TSENS_WAKE_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - reg_wakeup_th_high"]
    #[inline(always)]
    pub fn wakeup_th_high(&mut self) -> crate::FieldWriter<'_, TSENS_WAKE_SPEC, 8> {
        <crate::FieldWriter<'_, TSENS_WAKE_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 17 - reg_wakeup_mode"]
    #[inline(always)]
    pub fn wakeup_mode(&mut self) -> crate::BitWriter<'_, TSENS_WAKE_SPEC, WAKEUP_MODE> {
        <crate::BitWriter<'_, TSENS_WAKE_SPEC, WAKEUP_MODE>>::new(self, 17)
    }
    #[doc = "Bit 18 - reg_wakeup_en"]
    #[inline(always)]
    pub fn wakeup_en(&mut self) -> crate::BitWriter<'_, TSENS_WAKE_SPEC> {
        <crate::BitWriter<'_, TSENS_WAKE_SPEC>>::new(self, 18)
    }
}
#[doc = "`TSENS_WAKE` register"]
pub struct TSENS_WAKE_SPEC;
unsafe impl crate::RegisterSpec for TSENS_WAKE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff00;
}

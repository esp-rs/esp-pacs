#[doc = "Register `TARGET%s_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TARGET%s_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set work mode for system timer target 0. 0: work in a timedelay alarm mode; 1: work in periodic alarms mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PERIOD_MODE {
    #[doc = "0: Target alarm mode (one-shot)."]
    OneShot  = 0,
    #[doc = "1: Periodic alarm mode."]
    Periodic = 1,
}
impl From<PERIOD_MODE> for bool {
    #[inline(always)]
    fn from(variant: PERIOD_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PERIOD_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PERIOD_MODE {
        match self.bits {
            false => PERIOD_MODE::OneShot,
            true => PERIOD_MODE::Periodic,
        }
    }
    #[doc = "Target alarm mode (one-shot)."]
    #[inline(always)]
    pub fn is_one_shot(&self) -> bool {
        *self == PERIOD_MODE::OneShot
    }
    #[doc = "Periodic alarm mode."]
    #[inline(always)]
    pub fn is_periodic(&self) -> bool {
        *self == PERIOD_MODE::Periodic
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PERIOD_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Target alarm mode (one-shot)."]
    #[inline(always)]
    pub fn one_shot(self) -> &'a mut REG::W {
        self.variant(PERIOD_MODE::OneShot)
    }
    #[doc = "Periodic alarm mode."]
    #[inline(always)]
    pub fn periodic(self) -> &'a mut REG::W {
        self.variant(PERIOD_MODE::Periodic)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:29 - Set alarm period for system timer target 0, only valid in periodic alarms mode."]
    #[inline(always)]
    pub fn period(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
    #[doc = "Bit 30 - Set work mode for system timer target 0. 0: work in a timedelay alarm mode; 1: work in periodic alarms mode."]
    #[inline(always)]
    pub fn period_mode(&self) -> crate::BitReader<PERIOD_MODE> {
        <crate::BitReader<PERIOD_MODE>>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - System timer target 0 work enable."]
    #[inline(always)]
    pub fn work_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:29 - Set alarm period for system timer target 0, only valid in periodic alarms mode."]
    #[inline(always)]
    pub fn period(&mut self) -> crate::FieldWriter<'_, TARGET_CONF_SPEC, 30, u32> {
        <crate::FieldWriter<'_, TARGET_CONF_SPEC, 30, u32>>::new(self, 0)
    }
    #[doc = "Bit 30 - Set work mode for system timer target 0. 0: work in a timedelay alarm mode; 1: work in periodic alarms mode."]
    #[inline(always)]
    pub fn period_mode(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC, PERIOD_MODE> {
        <crate::BitWriter<'_, TARGET_CONF_SPEC, PERIOD_MODE>>::new(self, 30)
    }
    #[doc = "Bit 31 - System timer target 0 work enable."]
    #[inline(always)]
    pub fn work_en(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC> {
        <crate::BitWriter<'_, TARGET_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`TARGET%s_CONF` register"]
pub struct TARGET_CONF_SPEC;
unsafe impl crate::RegisterSpec for TARGET_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

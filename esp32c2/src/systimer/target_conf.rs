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
#[doc = "select which unit to compare\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TIMER_UNIT_SEL {
    #[doc = "0: Use counter value from UNIT0."]
    Unit0 = 0,
    #[doc = "1: Use counter value from UNIT1."]
    Unit1 = 1,
}
impl From<TIMER_UNIT_SEL> for bool {
    #[inline(always)]
    fn from(variant: TIMER_UNIT_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TIMER_UNIT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TIMER_UNIT_SEL {
        match self.bits {
            false => TIMER_UNIT_SEL::Unit0,
            true => TIMER_UNIT_SEL::Unit1,
        }
    }
    #[doc = "Use counter value from UNIT0."]
    #[inline(always)]
    pub fn is_unit0(&self) -> bool {
        *self == TIMER_UNIT_SEL::Unit0
    }
    #[doc = "Use counter value from UNIT1."]
    #[inline(always)]
    pub fn is_unit1(&self) -> bool {
        *self == TIMER_UNIT_SEL::Unit1
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TIMER_UNIT_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Use counter value from UNIT0."]
    #[inline(always)]
    pub fn unit0(self) -> &'a mut REG::W {
        self.variant(TIMER_UNIT_SEL::Unit0)
    }
    #[doc = "Use counter value from UNIT1."]
    #[inline(always)]
    pub fn unit1(self) -> &'a mut REG::W {
        self.variant(TIMER_UNIT_SEL::Unit1)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:25 - target0 period"]
    #[inline(always)]
    pub fn period(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 30 - Set target0 to period mode"]
    #[inline(always)]
    pub fn period_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn timer_unit_sel(&self) -> crate::BitReader<TIMER_UNIT_SEL> {
        <crate::BitReader<TIMER_UNIT_SEL>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25 - target0 period"]
    #[inline(always)]
    pub fn period(&mut self) -> crate::FieldWriter<'_, TARGET_CONF_SPEC, 26, u32> {
        <crate::FieldWriter<'_, TARGET_CONF_SPEC, 26, u32>>::new(self, 0)
    }
    #[doc = "Bit 30 - Set target0 to period mode"]
    #[inline(always)]
    pub fn period_mode(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC> {
        <crate::BitWriter<'_, TARGET_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn timer_unit_sel(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC, TIMER_UNIT_SEL> {
        <crate::BitWriter<'_, TARGET_CONF_SPEC, TIMER_UNIT_SEL>>::new(self, 31)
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

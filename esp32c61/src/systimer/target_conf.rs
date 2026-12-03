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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:25 - Configures COMP0 alarm period."]
    #[inline(always)]
    pub fn period(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 30 - Selects the two alarm modes for COMP0. \\\\ 0: Target mode\\\\ 1: Period mode\\\\"]
    #[inline(always)]
    pub fn period_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Chooses the counter value for comparison with COMP0.\\\\ 0: Use the count value from UNIT$0\\\\ 1: Use the count value from UNIT$1\\\\"]
    #[inline(always)]
    pub fn timer_unit_sel(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:25 - Configures COMP0 alarm period."]
    #[inline(always)]
    pub fn period(&mut self) -> crate::FieldWriter<'_, TARGET_CONF_SPEC, 26, u32> {
        <crate::FieldWriter<'_, TARGET_CONF_SPEC, 26, u32>>::new(self, 0)
    }
    #[doc = "Bit 30 - Selects the two alarm modes for COMP0. \\\\ 0: Target mode\\\\ 1: Period mode\\\\"]
    #[inline(always)]
    pub fn period_mode(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC> {
        <crate::BitWriter<'_, TARGET_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Chooses the counter value for comparison with COMP0.\\\\ 0: Use the count value from UNIT$0\\\\ 1: Use the count value from UNIT$1\\\\"]
    #[inline(always)]
    pub fn timer_unit_sel(&mut self) -> crate::BitWriter<'_, TARGET_CONF_SPEC> {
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

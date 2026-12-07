#[doc = "Register `PRO_DCACHE_TAG_POWER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_DCACHE_TAG_POWER_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to close clock gating of dcache tag memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to power dcache tag memory down, 0: follow rtc_lslp_pd, 1: power down"]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to power dcache tag memory down, 0: follow rtc_lslp_pd, 1: power up"]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to close clock gating of dcache tag memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to power dcache tag memory down, 0: follow rtc_lslp_pd, 1: power down"]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_pd(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to power dcache tag memory down, 0: follow rtc_lslp_pd, 1: power up"]
    #[inline(always)]
    pub fn pro_dcache_tag_mem_force_pu(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_TAG_POWER_CTRL_SPEC>>::new(self, 2)
    }
}
#[doc = "`PRO_DCACHE_TAG_POWER_CTRL` register"]
pub struct PRO_DCACHE_TAG_POWER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PRO_DCACHE_TAG_POWER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x05;
}

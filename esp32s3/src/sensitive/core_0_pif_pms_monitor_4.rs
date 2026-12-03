#[doc = "Register `CORE_0_PIF_PMS_MONITOR_4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_PIF_PMS_MONITOR_4` writer"]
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
    #[doc = "Bit 0 - Set 1 to clear interrupt that core0 initiate unsupported access type."]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to enable interrupt that core0 initiate unsupported access type."]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to clear interrupt that core0 initiate unsupported access type."]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_PIF_PMS_MONITOR_4_SPEC> {
        <crate::BitWriter<'_, CORE_0_PIF_PMS_MONITOR_4_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to enable interrupt that core0 initiate unsupported access type."]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_en(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_PIF_PMS_MONITOR_4_SPEC> {
        <crate::BitWriter<'_, CORE_0_PIF_PMS_MONITOR_4_SPEC>>::new(self, 1)
    }
}
#[doc = "`CORE_0_PIF_PMS_MONITOR_4` register"]
pub struct CORE_0_PIF_PMS_MONITOR_4_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_PIF_PMS_MONITOR_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}

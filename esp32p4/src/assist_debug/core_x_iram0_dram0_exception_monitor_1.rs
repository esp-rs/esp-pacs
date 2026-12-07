#[doc = "Register `CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1` writer"]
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
    #[doc = "Bits 0:19 - reg_core_x_iram0_dram0_limit_cycle_1"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_limit_cycle_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - reg_core_x_iram0_dram0_limit_cycle_1"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_limit_cycle_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_SPEC, 20, u32> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1` register"]
pub struct CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_SPEC;
unsafe impl crate::RegisterSpec for CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

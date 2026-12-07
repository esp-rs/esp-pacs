#[doc = "Register `CPU_WFI_DELAY_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_WFI_DELAY_CTRL0` writer"]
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
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn cpuicm_delay_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn cpuicm_delay_num(&mut self) -> crate::FieldWriter<'_, CPU_WFI_DELAY_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, CPU_WFI_DELAY_CTRL0_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`CPU_WFI_DELAY_CTRL0` register"]
pub struct CPU_WFI_DELAY_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CPU_WFI_DELAY_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

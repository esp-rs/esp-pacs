#[doc = "Register `CPU_INTR_FROM_CPU%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_INTR_FROM_CPU%s` writer"]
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
    #[doc = "Bit 0 - Set this bit to generate CPU interrupt 0. This bit needs to be reset by software in the ISR process."]
    #[inline(always)]
    pub fn cpu_intr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to generate CPU interrupt 0. This bit needs to be reset by software in the ISR process."]
    #[inline(always)]
    pub fn cpu_intr(&mut self) -> crate::BitWriter<'_, CPU_INTR_FROM_CPU_SPEC> {
        <crate::BitWriter<'_, CPU_INTR_FROM_CPU_SPEC>>::new(self, 0)
    }
}
#[doc = "`CPU_INTR_FROM_CPU%s` register"]
pub struct CPU_INTR_FROM_CPU_SPEC;
unsafe impl crate::RegisterSpec for CPU_INTR_FROM_CPU_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

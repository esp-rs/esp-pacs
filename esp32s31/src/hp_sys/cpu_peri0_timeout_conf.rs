#[doc = "Register `CPU_PERI0_TIMEOUT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_PERI0_TIMEOUT_CONF` writer"]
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
    #[doc = "Bits 0:15 - Configures the timeout threshold for bus access for accessing CPU peripheral0 register in the number of clock cycles of the clock domain."]
    #[inline(always)]
    pub fn cpu_peri0_timeout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 17 - Configures whether or not to enable timeout protection for accessing CPU peripheral0 registers.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn cpu_peri0_timeout_protect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the timeout threshold for bus access for accessing CPU peripheral0 register in the number of clock cycles of the clock domain."]
    #[inline(always)]
    pub fn cpu_peri0_timeout_thres(
        &mut self,
    ) -> crate::FieldWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - Write 1 to clear timeout interrupt."]
    #[inline(always)]
    pub fn cpu_peri0_timeout_int_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether or not to enable timeout protection for accessing CPU peripheral0 registers.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn cpu_peri0_timeout_protect_en(
        &mut self,
    ) -> crate::BitWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC> {
        <crate::BitWriter<'_, CPU_PERI0_TIMEOUT_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`CPU_PERI0_TIMEOUT_CONF` register"]
pub struct CPU_PERI0_TIMEOUT_CONF_SPEC;
unsafe impl crate::RegisterSpec for CPU_PERI0_TIMEOUT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0002_ffff;
}

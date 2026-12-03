#[doc = "Register `ADDR7LOW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR7LOW` writer"]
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
    #[doc = "Bits 0:31 - This register is present only when Enable MAC Address7 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn addrlo_7(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This register is present only when Enable MAC Address7 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn addrlo_7(&mut self) -> crate::FieldWriter<'_, ADDR7LOW_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ADDR7LOW_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ADDR7LOW` register"]
pub struct ADDR7LOW_SPEC;
unsafe impl crate::RegisterSpec for ADDR7LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}

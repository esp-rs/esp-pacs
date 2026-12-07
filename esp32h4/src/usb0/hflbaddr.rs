#[doc = "Register `HFLBAddr` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HFLBAddr` writer"]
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
    #[doc = "Bits 0:31 - The starting address of the Frame list. This register is used only for Isochronous and Interrupt Channels."]
    #[inline(always)]
    pub fn hflbaddr_hflbaddr(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - The starting address of the Frame list. This register is used only for Isochronous and Interrupt Channels."]
    #[inline(always)]
    pub fn hflbaddr_hflbaddr(&mut self) -> crate::FieldWriter<'_, HFLBADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HFLBADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HFLBAddr` register"]
pub struct HFLBADDR_SPEC;
unsafe impl crate::RegisterSpec for HFLBADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

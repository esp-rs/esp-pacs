#[doc = "Register `BLECURRENTRXDESCPTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLECURRENTRXDESCPTR` writer"]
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
    #[doc = "Bits 0:14 - Pointer that determines the starting point of the RX Buffer Chained List"]
    #[inline(always)]
    pub fn currentrxdescptr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:30 - Pointer that determines the starting point of the Exchange Table"]
    #[inline(always)]
    pub fn etptr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:14 - Pointer that determines the starting point of the RX Buffer Chained List"]
    #[inline(always)]
    pub fn currentrxdescptr(
        &mut self,
    ) -> crate::FieldWriter<'_, BLECURRENTRXDESCPTR_SPEC, 15, u16> {
        <crate::FieldWriter<'_, BLECURRENTRXDESCPTR_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:30 - Pointer that determines the starting point of the Exchange Table"]
    #[inline(always)]
    pub fn etptr(&mut self) -> crate::FieldWriter<'_, BLECURRENTRXDESCPTR_SPEC, 15, u16> {
        <crate::FieldWriter<'_, BLECURRENTRXDESCPTR_SPEC, 15, u16>>::new(self, 16)
    }
}
#[doc = "`BLECURRENTRXDESCPTR` register"]
pub struct BLECURRENTRXDESCPTR_SPEC;
unsafe impl crate::RegisterSpec for BLECURRENTRXDESCPTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

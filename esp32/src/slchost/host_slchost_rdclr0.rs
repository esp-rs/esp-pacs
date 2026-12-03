#[doc = "Register `HOST_SLCHOST_RDCLR0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SLCHOST_RDCLR0` writer"]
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
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn host_slchost_slc0_bit7_clraddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17"]
    #[inline(always)]
    pub fn host_slchost_slc0_bit6_clraddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn host_slchost_slc0_bit7_clraddr(
        &mut self,
    ) -> crate::FieldWriter<'_, HOST_SLCHOST_RDCLR0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, HOST_SLCHOST_RDCLR0_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17"]
    #[inline(always)]
    pub fn host_slchost_slc0_bit6_clraddr(
        &mut self,
    ) -> crate::FieldWriter<'_, HOST_SLCHOST_RDCLR0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, HOST_SLCHOST_RDCLR0_SPEC, 9, u16>>::new(self, 9)
    }
}
#[doc = "`HOST_SLCHOST_RDCLR0` register"]
pub struct HOST_SLCHOST_RDCLR0_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_RDCLR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_c044;
}

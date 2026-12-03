#[doc = "Register `AWB_BX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_BX` writer"]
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
    #[doc = "Bits 0:11 - Configures every block x size, min number is 4"]
    #[inline(always)]
    pub fn awb_x_bsize(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - Configures first block start x address"]
    #[inline(always)]
    pub fn awb_x_start(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - Configures every block x size, min number is 4"]
    #[inline(always)]
    pub fn awb_x_bsize(&mut self) -> crate::FieldWriter<'_, AWB_BX_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_BX_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - Configures first block start x address"]
    #[inline(always)]
    pub fn awb_x_start(&mut self) -> crate::FieldWriter<'_, AWB_BX_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_BX_SPEC, 12, u16>>::new(self, 12)
    }
}
#[doc = "`AWB_BX` register"]
pub struct AWB_BX_SPEC;
unsafe impl crate::RegisterSpec for AWB_BX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

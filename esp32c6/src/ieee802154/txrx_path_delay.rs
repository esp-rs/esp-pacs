#[doc = "Register `TXRX_PATH_DELAY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TXRX_PATH_DELAY` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn tx_path_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn rx_path_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn tx_path_delay(&mut self) -> crate::FieldWriter<'_, TXRX_PATH_DELAY_SPEC, 6> {
        <crate::FieldWriter<'_, TXRX_PATH_DELAY_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn rx_path_delay(&mut self) -> crate::FieldWriter<'_, TXRX_PATH_DELAY_SPEC, 6> {
        <crate::FieldWriter<'_, TXRX_PATH_DELAY_SPEC, 6>>::new(self, 16)
    }
}
#[doc = "`TXRX_PATH_DELAY` register"]
pub struct TXRX_PATH_DELAY_SPEC;
unsafe impl crate::RegisterSpec for TXRX_PATH_DELAY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

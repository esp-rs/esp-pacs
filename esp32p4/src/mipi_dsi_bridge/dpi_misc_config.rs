#[doc = "Register `DPI_MISC_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_MISC_CONFIG` writer"]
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
    #[doc = "Bit 0 - this bit configures enable of dpi output, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpi_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 4:15 - this field configures the underrun interrupt musk, when underrun occurs and line cnt is less then this field"]
    #[inline(always)]
    pub fn fifo_underrun_discard_vcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures enable of dpi output, 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpi_en(&mut self) -> crate::BitWriter<'_, DPI_MISC_CONFIG_SPEC> {
        <crate::BitWriter<'_, DPI_MISC_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 4:15 - this field configures the underrun interrupt musk, when underrun occurs and line cnt is less then this field"]
    #[inline(always)]
    pub fn fifo_underrun_discard_vcnt(
        &mut self,
    ) -> crate::FieldWriter<'_, DPI_MISC_CONFIG_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DPI_MISC_CONFIG_SPEC, 12, u16>>::new(self, 4)
    }
}
#[doc = "`DPI_MISC_CONFIG` register"]
pub struct DPI_MISC_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for DPI_MISC_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x19d0;
}

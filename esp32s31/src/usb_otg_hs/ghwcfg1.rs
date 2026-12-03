#[doc = "Register `GHWCFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - This 32-bit field uses two bits per endpoint to determine the endpoint direction. Endpoint - Bits \\[31:30\\]: Endpoint 15 direction - Bits \\[29:28\\]: Endpoint 14 direction ... - Bits \\[3:2\\]: Endpoint 1 direction - Bits\\[1:0\\]: Endpoint 0 direction (always BIDIR) Direction - 2'b00: BIDIR (IN and OUT) endpoint - 2'b01: IN endpoint - 2'b10: OUT endpoint - 2'b11: Reserved Note: This field is configured using the OTG_EP_DIR_1(n) parameter."]
    #[inline(always)]
    pub fn epdir(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`GHWCFG1` register"]
pub struct GHWCFG1_SPEC;
unsafe impl crate::RegisterSpec for GHWCFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}

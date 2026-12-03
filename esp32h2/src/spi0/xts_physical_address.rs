#[doc = "Register `XTS_PHYSICAL_ADDRESS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTS_PHYSICAL_ADDRESS` writer"]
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
    #[doc = "Bits 0:25 - This bits stores the physical-address parameter which will be used in manual encryption calculation. This value should aligned with byte number decided by line-size parameter."]
    #[inline(always)]
    pub fn spi_xts_physical_address(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25 - This bits stores the physical-address parameter which will be used in manual encryption calculation. This value should aligned with byte number decided by line-size parameter."]
    #[inline(always)]
    pub fn spi_xts_physical_address(
        &mut self,
    ) -> crate::FieldWriter<'_, XTS_PHYSICAL_ADDRESS_SPEC, 26, u32> {
        <crate::FieldWriter<'_, XTS_PHYSICAL_ADDRESS_SPEC, 26, u32>>::new(self, 0)
    }
}
#[doc = "`XTS_PHYSICAL_ADDRESS` register"]
pub struct XTS_PHYSICAL_ADDRESS_SPEC;
unsafe impl crate::RegisterSpec for XTS_PHYSICAL_ADDRESS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

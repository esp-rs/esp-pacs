#[doc = "Register `PHYSICAL_ADDRESS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHYSICAL_ADDRESS` writer"]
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
    #[doc = "Bits 0:29 - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes. If linesize is 64-byte, the physical address should be aligned of 64 bytes."]
    #[inline(always)]
    pub fn physical_address(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:29 - Those bits stores the physical address. If linesize is 16-byte, the physical address should be aligned of 16 bytes. If linesize is 32-byte, the physical address should be aligned of 32 bytes. If linesize is 64-byte, the physical address should be aligned of 64 bytes."]
    #[inline(always)]
    pub fn physical_address(&mut self) -> crate::FieldWriter<'_, PHYSICAL_ADDRESS_SPEC, 30, u32> {
        <crate::FieldWriter<'_, PHYSICAL_ADDRESS_SPEC, 30, u32>>::new(self, 0)
    }
}
#[doc = "`PHYSICAL_ADDRESS` register"]
pub struct PHYSICAL_ADDRESS_SPEC;
unsafe impl crate::RegisterSpec for PHYSICAL_ADDRESS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

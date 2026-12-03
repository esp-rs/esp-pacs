#[doc = "Register `ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR` writer"]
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
    #[doc = "Bits 0:31 - In user mode, it is the memory address. other then the bit0-bit23 is the memory address, the bit24-bit31 are the byte length of a transfer."]
    #[inline(always)]
    pub fn usr_addr_value(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - In user mode, it is the memory address. other then the bit0-bit23 is the memory address, the bit24-bit31 are the byte length of a transfer."]
    #[inline(always)]
    pub fn usr_addr_value(&mut self) -> crate::FieldWriter<'_, ADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ADDR` register"]
pub struct ADDR_SPEC;
unsafe impl crate::RegisterSpec for ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

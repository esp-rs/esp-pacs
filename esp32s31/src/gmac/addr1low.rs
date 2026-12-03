#[doc = "Register `ADDR1LOW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR1LOW` writer"]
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
    #[doc = "Bits 0:31 - MAC Address1 \\[31:0\\] This field contains the lower 32 bits of the second 6byte MAC address The content of this field is undefined until loaded by the Application after the initialization process"]
    #[inline(always)]
    pub fn addrlo_1(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - MAC Address1 \\[31:0\\] This field contains the lower 32 bits of the second 6byte MAC address The content of this field is undefined until loaded by the Application after the initialization process"]
    #[inline(always)]
    pub fn addrlo_1(&mut self) -> crate::FieldWriter<'_, ADDR1LOW_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ADDR1LOW_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ADDR1LOW` register"]
pub struct ADDR1LOW_SPEC;
unsafe impl crate::RegisterSpec for ADDR1LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}

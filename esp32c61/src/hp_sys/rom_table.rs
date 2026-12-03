#[doc = "Register `ROM_TABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROM_TABLE` writer"]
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
    #[doc = "Bits 0:31 - Software ROM-Table register, whose content can be modified only when HP_SYSTEM_ROM_TABLE_LOCK is 0."]
    #[inline(always)]
    pub fn rom_table(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Software ROM-Table register, whose content can be modified only when HP_SYSTEM_ROM_TABLE_LOCK is 0."]
    #[inline(always)]
    pub fn rom_table(&mut self) -> crate::FieldWriter<'_, ROM_TABLE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ROM_TABLE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ROM_TABLE` register"]
pub struct ROM_TABLE_SPEC;
unsafe impl crate::RegisterSpec for ROM_TABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

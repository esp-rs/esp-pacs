#[doc = "Register `MEM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CTRL` writer"]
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
    #[doc = "Bit 0 - force off lp memory"]
    #[inline(always)]
    pub fn lp_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - force on lp memory"]
    #[inline(always)]
    pub fn lp_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - force off huk memory"]
    #[inline(always)]
    pub fn huk_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - force on huk memory"]
    #[inline(always)]
    pub fn huk_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - force off lp memory"]
    #[inline(always)]
    pub fn lp_mem_force_pd(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - force on lp memory"]
    #[inline(always)]
    pub fn lp_mem_force_pu(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - force off huk memory"]
    #[inline(always)]
    pub fn huk_mem_force_pd(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - force on huk memory"]
    #[inline(always)]
    pub fn huk_mem_force_pu(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`MEM_CTRL` register"]
pub struct MEM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for MEM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x06;
}

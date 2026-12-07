#[doc = "Register `MASTER_SECURITY_OVERRIDE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MASTER_SECURITY_OVERRIDE` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_master_security_override_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_master_security_override_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_master_security_override_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn reg_master_security_override_3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_master_security_override_4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_master_security_override_5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_master_security_override_0(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_master_security_override_1(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_master_security_override_2(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn reg_master_security_override_3(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_master_security_override_4(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_master_security_override_5(
        &mut self,
    ) -> crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC> {
        <crate::BitWriter<'_, MASTER_SECURITY_OVERRIDE_SPEC>>::new(self, 5)
    }
}
#[doc = "`MASTER_SECURITY_OVERRIDE` register"]
pub struct MASTER_SECURITY_OVERRIDE_SPEC;
unsafe impl crate::RegisterSpec for MASTER_SECURITY_OVERRIDE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

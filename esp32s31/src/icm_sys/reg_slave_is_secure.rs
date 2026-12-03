#[doc = "Register `REG_SLAVE_IS_SECURE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REG_SLAVE_IS_SECURE` writer"]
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
    pub fn reg_slave_is_secure_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_slave_is_secure_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_slave_is_secure_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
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
    pub fn reg_slave_is_secure_0(&mut self) -> crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC> {
        <crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_slave_is_secure_1(&mut self) -> crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC> {
        <crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_slave_is_secure_2(&mut self) -> crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC> {
        <crate::BitWriter<'_, REG_SLAVE_IS_SECURE_SPEC>>::new(self, 2)
    }
}
#[doc = "`REG_SLAVE_IS_SECURE` register"]
pub struct REG_SLAVE_IS_SECURE_SPEC;
unsafe impl crate::RegisterSpec for REG_SLAVE_IS_SECURE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

#[doc = "Register `PRO_DCACHE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_DCACHE_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to activate the data cache. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn pro_dcache_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to configure cache memory size.0: 8KB, 1: 16KB"]
    #[inline(always)]
    pub fn pro_dcache_setsize_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to configure cache block size.0: 16 bytes, 1: 32 bytes"]
    #[inline(always)]
    pub fn pro_dcache_blocksize_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8 - The bit is used to enable invalidate operation. It will be cleared by hardware after invalidate operation done."]
    #[inline(always)]
    pub fn pro_dcache_invalidate_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The bit is used to indicate invalidate operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_invalidate_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The bit is used to enable flush operation. It will be cleared by hardware after flush operation done."]
    #[inline(always)]
    pub fn pro_dcache_flush_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The bit is used to indicate flush operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_flush_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The bit is used to enable clean operation. It will be cleared by hardware after clean operation done."]
    #[inline(always)]
    pub fn pro_dcache_clean_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The bit is used to indicate clean operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_clean_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - The bit is used to enable pre-lock operation which is combined with PRO_DCACHE_LOCK0_ADDR_REG and PRO_DCACHE_LOCK0_SIZE_REG."]
    #[inline(always)]
    pub fn pro_dcache_lock0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The bit is used to enable pre-lock operation which is combined with PRO_DCACHE_LOCK1_ADDR_REG and PRO_DCACHE_LOCK1_SIZE_REG."]
    #[inline(always)]
    pub fn pro_dcache_lock1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - The bit is used to enable and disable conditional-preload operation. It is combined with pre_dcache_autoload_done. 1: enable, 0: disable."]
    #[inline(always)]
    pub fn pro_dcache_autoload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - The bit is used to indicate conditional-preload operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_autoload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
    #[inline(always)]
    pub fn pro_dcache_preload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - The bit is used to indicate preload operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_preload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
    #[inline(always)]
    pub fn pro_dcache_unlock_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - The bit is used to indicate unlock operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_unlock_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
    #[inline(always)]
    pub fn pro_dcache_lock_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - The bit is used to indicate lock operation is finished."]
    #[inline(always)]
    pub fn pro_dcache_lock_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to activate the data cache. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn pro_dcache_enable(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - The bit is used to configure cache memory size.0: 8KB, 1: 16KB"]
    #[inline(always)]
    pub fn pro_dcache_setsize_mode(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to configure cache block size.0: 16 bytes, 1: 32 bytes"]
    #[inline(always)]
    pub fn pro_dcache_blocksize_mode(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 8 - The bit is used to enable invalidate operation. It will be cleared by hardware after invalidate operation done."]
    #[inline(always)]
    pub fn pro_dcache_invalidate_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 10 - The bit is used to enable flush operation. It will be cleared by hardware after flush operation done."]
    #[inline(always)]
    pub fn pro_dcache_flush_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 12 - The bit is used to enable clean operation. It will be cleared by hardware after clean operation done."]
    #[inline(always)]
    pub fn pro_dcache_clean_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 14 - The bit is used to enable pre-lock operation which is combined with PRO_DCACHE_LOCK0_ADDR_REG and PRO_DCACHE_LOCK0_SIZE_REG."]
    #[inline(always)]
    pub fn pro_dcache_lock0_en(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The bit is used to enable pre-lock operation which is combined with PRO_DCACHE_LOCK1_ADDR_REG and PRO_DCACHE_LOCK1_SIZE_REG."]
    #[inline(always)]
    pub fn pro_dcache_lock1_en(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 18 - The bit is used to enable and disable conditional-preload operation. It is combined with pre_dcache_autoload_done. 1: enable, 0: disable."]
    #[inline(always)]
    pub fn pro_dcache_autoload_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 20 - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
    #[inline(always)]
    pub fn pro_dcache_preload_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 22 - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
    #[inline(always)]
    pub fn pro_dcache_unlock_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 24 - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
    #[inline(always)]
    pub fn pro_dcache_lock_ena(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL_SPEC>>::new(self, 24)
    }
}
#[doc = "`PRO_DCACHE_CTRL` register"]
pub struct PRO_DCACHE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PRO_DCACHE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}

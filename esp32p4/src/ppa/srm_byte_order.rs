#[doc = "Register `SRM_BYTE_ORDER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRM_BYTE_ORDER` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "sel srm pix_blk size, 0:32x32, 1:16x16\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MACRO_BLOCK_SIZE {
    #[doc = "0: 32x32 macro block size (chip rev >= v3.0)."]
    Size32x32 = 0,
    #[doc = "1: 16x16 macro block size."]
    Size16x16 = 1,
}
impl From<MACRO_BLOCK_SIZE> for bool {
    #[inline(always)]
    fn from(variant: MACRO_BLOCK_SIZE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MACRO_BLOCK_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MACRO_BLOCK_SIZE {
        match self.bits {
            false => MACRO_BLOCK_SIZE::Size32x32,
            true => MACRO_BLOCK_SIZE::Size16x16,
        }
    }
    #[doc = "32x32 macro block size (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn is_size32x32(&self) -> bool {
        *self == MACRO_BLOCK_SIZE::Size32x32
    }
    #[doc = "16x16 macro block size."]
    #[inline(always)]
    pub fn is_size16x16(&self) -> bool {
        *self == MACRO_BLOCK_SIZE::Size16x16
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MACRO_BLOCK_SIZE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "32x32 macro block size (chip rev >= v3.0)."]
    #[inline(always)]
    pub fn size32x32(self) -> &'a mut REG::W {
        self.variant(MACRO_BLOCK_SIZE::Size32x32)
    }
    #[doc = "16x16 macro block size."]
    #[inline(always)]
    pub fn size16x16(self) -> &'a mut REG::W {
        self.variant(MACRO_BLOCK_SIZE::Size16x16)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn srm_rx_byte_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn srm_rx_rgb_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to 1 to bypass the macro block order function. This function is used to improve efficient accessing external memory."]
    #[inline(always)]
    pub fn srm_macro_bk_ro_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - sel srm pix_blk size, 0:32x32, 1:16x16"]
    #[inline(always)]
    pub fn srm_bk_size_sel(&self) -> crate::BitReader<MACRO_BLOCK_SIZE> {
        <crate::BitReader<MACRO_BLOCK_SIZE>>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn srm_rx_byte_swap_en(&mut self) -> crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn srm_rx_rgb_swap_en(&mut self) -> crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to 1 to bypass the macro block order function. This function is used to improve efficient accessing external memory."]
    #[inline(always)]
    pub fn srm_macro_bk_ro_bypass(&mut self) -> crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - sel srm pix_blk size, 0:32x32, 1:16x16"]
    #[inline(always)]
    pub fn srm_bk_size_sel(
        &mut self,
    ) -> crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC, MACRO_BLOCK_SIZE> {
        <crate::BitWriter<'_, SRM_BYTE_ORDER_SPEC, MACRO_BLOCK_SIZE>>::new(self, 3)
    }
}
#[doc = "`SRM_BYTE_ORDER` register"]
pub struct SRM_BYTE_ORDER_SPEC;
unsafe impl crate::RegisterSpec for SRM_BYTE_ORDER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}

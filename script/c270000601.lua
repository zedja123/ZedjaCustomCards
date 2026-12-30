--Zerg Queen
--Zerg Queen
--scripted by Zedja
local SET_ZERG=0xe06
local TOKEN_LARVA=270000699
local CARD_DRONE=270000600
local s,id=GetID()
function s.initial_effect(c)
	--Special Summon this card from your hand
	local e1=Effect.CreateEffect(c)
	e1:SetDescription(aux.Stringid(id,0))
	e1:SetCategory(CATEGORY_SPECIAL_SUMMON)
	e1:SetType(EFFECT_TYPE_IGNITION)
	e1:SetRange(LOCATION_HAND)
	e1:SetCountLimit(1,id)
	e1:SetCondition(function(e,tp) return Duel.IsExistingMatchingCard(aux.FaceupFilter(Card.IsSetCard,SET_ZERG),tp,LOCATION_ONFIELD,0,1,nil) end)
	e1:SetTarget(s.selfsptg)
	e1:SetOperation(s.selfspop)
	c:RegisterEffect(e1)
	--Special Summon 1 "Larva Token"
	local e2=Effect.CreateEffect(c)
	e2:SetDescription(aux.Stringid(id,1))
	e2:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_TOKEN)
	e2:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e2:SetProperty(EFFECT_FLAG_DELAY)
	e2:SetCode(EVENT_SUMMON_SUCCESS)
	e2:SetCountLimit(1,{id,1})
	e2:SetTarget(s.tktg)
	e2:SetOperation(s.tkop)
	c:RegisterEffect(e2)
	local e3=e2:Clone()
	e3:SetCode(EVENT_SPSUMMON_SUCCESS)
	c:RegisterEffect(e3)
	--Special Summon 1 "Zerg Drone" from your Deck
	local e4=Effect.CreateEffect(c)
	e4:SetDescription(aux.Stringid(id,2))
	e4:SetCategory(CATEGORY_SPECIAL_SUMMON)
	e4:SetType(EFFECT_TYPE_QUICK_O)
	e4:SetCode(EVENT_FREE_CHAIN)
	e4:SetRange(LOCATION_MZONE)
	e4:SetCountLimit(1,{id,2})
	e4:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER)
	e4:SetCondition(function() return Duel.IsMainPhase() end)
	e4:SetCost(s.dronecost)
	e4:SetTarget(s.dronetg)
	e4:SetOperation(s.droneop)
	c:RegisterEffect(e4)
	--Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Spell you control, using monsters you control as material
	local fusion_params={handler=c,fusfilter=s.fusfilter,matfilter=Fusion.OnFieldMat}
	local e5=Effect.CreateEffect(c)
	e5:SetDescription(aux.Stringid(id,5))
	e5:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_FUSION_SUMMON)
	e5:SetType(EFFECT_TYPE_QUICK_O)
	e5:SetCode(EVENT_FREE_CHAIN)
	e5:SetRange(LOCATION_MZONE)
	e5:SetCountLimit(1,{id,3})
	e5:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER)
	e5:SetCondition(function(e,tp) return Duel.IsMainPhase(1-tp) end)
	e5:SetTarget(Fusion.SummonEffTG(fusion_params))
	e5:SetOperation(Fusion.SummonEffOP(fusion_params))
	c:RegisterEffect(e5)
end
s.listed_names={TOKEN_LARVA,CARD_DRONE}
s.listed_series={SET_ZERG}
function s.selfsptg(e,tp,eg,ep,ev,re,r,rp,chk)
	local c=e:GetHandler()
	if chk==0 then return Duel.GetLocationCount(tp,LOCATION_MZONE)>0 and c:IsCanBeSpecialSummoned(e,0,tp,false,false) end
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,c,1,tp,0)
end
function s.selfspop(e,tp,eg,ep,ev,re,r,rp)
	local c=e:GetHandler()
	if c:IsRelateToEffect(e) then
		Duel.SpecialSummon(c,0,tp,tp,false,false,POS_FACEUP)
	end
end
function s.tktg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return s.maxlarva(tp)>0 and s.canlarva(tp) end
	Duel.SetOperationInfo(0,CATEGORY_TOKEN,nil,1,tp,0)
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,0)
end
function s.tkop(e,tp,eg,ep,ev,re,r,rp)
	if s.maxlarva(tp)>0 and s.canlarva(tp) then
		s.spawn(e,tp,1)
	end
	s.lock(e,tp)
end
function s.dronecost(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.CheckReleaseGroupCost(tp,Card.IsCode,1,false,aux.ReleaseCheckMMZ,nil,TOKEN_LARVA) end
	local g=Duel.SelectReleaseGroupCost(tp,Card.IsCode,1,1,false,aux.ReleaseCheckMMZ,nil,TOKEN_LARVA)
	Duel.Release(g,REASON_COST)
end
function s.dronefilter(c,e,tp)
	return c:IsCode(CARD_DRONE) and c:IsCanBeSpecialSummoned(e,0,tp,false,false)
end
function s.dronetg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.dronefilter,tp,LOCATION_DECK,0,1,nil,e,tp) end
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,LOCATION_DECK)
end
function s.droneop(e,tp,eg,ep,ev,re,r,rp)
	if Duel.GetLocationCount(tp,LOCATION_MZONE)<=0 then return end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_SPSUMMON)
	local g=Duel.SelectMatchingCard(tp,s.dronefilter,tp,LOCATION_DECK,0,1,1,nil,e,tp)
	if #g>0 then
		Duel.SpecialSummon(g,0,tp,tp,false,false,POS_FACEUP)
	end
end
function s.structfilter(c,fc)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsContinuousSpell() and fc:ListsCode(c:GetCode())
end
function s.fusfilter(c,tp)
	return Duel.IsExistingMatchingCard(s.structfilter,tp,LOCATION_ONFIELD,0,1,nil,c)
end
function s.larvasum(e,c)
	return not c:IsSetCard(SET_ZERG)
end
function s.larvamat(e,c,sumtype,tp)
	if not c or c:IsSetCard(SET_ZERG) then return false end
	return sumtype==SUMMON_TYPE_FUSION or sumtype==SUMMON_TYPE_SYNCHRO or sumtype==SUMMON_TYPE_LINK
end
function s.canlarva(tp)
	return Duel.IsPlayerCanSpecialSummonMonster(tp,TOKEN_LARVA,0,TYPES_TOKEN,0,0,1,RACE_INSECT,ATTRIBUTE_EARTH)
end
function s.maxlarva(tp)
	local ft=Duel.GetLocationCount(tp,LOCATION_MZONE)
	if ft>1 and Duel.IsPlayerAffectedByEffect(tp,CARD_BLUEEYES_SPIRIT) then ft=1 end
	return ft
end
function s.spawn(e,tp,ct)
	local c=e:GetHandler()
	for i=1,ct do
		local token=Duel.CreateToken(tp,TOKEN_LARVA)
		if Duel.SpecialSummonStep(token,0,tp,tp,false,false,POS_FACEUP) then
			--Cannot be Tributed for a Tribute Summon, except for a "Zerg" monster
			local e1=Effect.CreateEffect(c)
			e1:SetType(EFFECT_TYPE_SINGLE)
			e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
			e1:SetCode(EFFECT_UNRELEASABLE_SUM)
			e1:SetValue(s.larvasum)
			e1:SetReset(RESET_EVENT|RESETS_STANDARD)
			token:RegisterEffect(e1,true)
			--Cannot be used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster
			local e2=Effect.CreateEffect(c)
			e2:SetDescription(aux.Stringid(id,3))
			e2:SetType(EFFECT_TYPE_SINGLE)
			e2:SetProperty(EFFECT_FLAG_CANNOT_DISABLE+EFFECT_FLAG_CLIENT_HINT)
			e2:SetCode(EFFECT_CANNOT_BE_MATERIAL)
			e2:SetValue(s.larvamat)
			e2:SetReset(RESET_EVENT|RESETS_STANDARD)
			token:RegisterEffect(e2,true)
		end
	end
	Duel.SpecialSummonComplete()
end
function s.lock(e,tp)
	--You cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters
	local e1=Effect.CreateEffect(e:GetHandler())
	e1:SetDescription(aux.Stringid(id,4))
	e1:SetType(EFFECT_TYPE_FIELD)
	e1:SetProperty(EFFECT_FLAG_PLAYER_TARGET+EFFECT_FLAG_CLIENT_HINT)
	e1:SetCode(EFFECT_CANNOT_SPECIAL_SUMMON)
	e1:SetTargetRange(1,0)
	e1:SetTarget(function(e,c) return c:IsLocation(LOCATION_EXTRA) and not c:IsSetCard(SET_ZERG) end)
	e1:SetReset(RESET_PHASE|PHASE_END)
	Duel.RegisterEffect(e1,tp)
	--"Clock Lizard" check
	aux.addTempLizardCheck(e:GetHandler(),tp,function(e,c) return not c:IsOriginalSetCard(SET_ZERG) end)
end

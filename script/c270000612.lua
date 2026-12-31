--Zerg Metamorphosis
--Zerg Metamorphosis
--scripted by Zedja
local SET_ZERG=0xe06
local TOKEN_LARVA=270000699
local CARD_DRONE=270000600
local CARD_QUEEN=270000601
local s,id=GetID()
function s.initial_effect(c)
	--Add 1 "Zerg Drone" or 1 "Zerg Queen" from your Deck to your hand
	local e1=Effect.CreateEffect(c)
	e1:SetDescription(aux.Stringid(id,0))
	e1:SetCategory(CATEGORY_TOHAND+CATEGORY_SEARCH+CATEGORY_SPECIAL_SUMMON+CATEGORY_TOKEN)
	e1:SetType(EFFECT_TYPE_ACTIVATE)
	e1:SetCode(EVENT_FREE_CHAIN)
	e1:SetCountLimit(1,id,EFFECT_COUNT_CODE_OATH)
	e1:SetTarget(s.target)
	e1:SetOperation(s.activate)
	c:RegisterEffect(e1)
end
s.listed_names={CARD_DRONE,CARD_QUEEN,TOKEN_LARVA}
s.listed_series={SET_ZERG}
function s.thfilter(c)
	return c:IsCode(CARD_DRONE,CARD_QUEEN) and c:IsAbleToHand()
end
function s.structfilter(c)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsContinuousTrap()
end
function s.target(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.thfilter,tp,LOCATION_DECK,0,1,nil) end
	Duel.SetOperationInfo(0,CATEGORY_TOHAND,nil,1,tp,LOCATION_DECK)
	Duel.SetPossibleOperationInfo(0,CATEGORY_TOKEN,nil,1,tp,0)
	Duel.SetPossibleOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,0)
end
function s.activate(e,tp,eg,ep,ev,re,r,rp)
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_ATOHAND)
	local g=Duel.SelectMatchingCard(tp,s.thfilter,tp,LOCATION_DECK,0,1,1,nil)
	if #g>0 and Duel.SendtoHand(g,nil,REASON_EFFECT)>0 and g:GetFirst():IsLocation(LOCATION_HAND) then
		Duel.ConfirmCards(1-tp,g)
		Duel.ShuffleHand(tp)
		if Duel.IsExistingMatchingCard(s.structfilter,tp,LOCATION_ONFIELD,0,1,nil) then
			if s.maxlarva(tp)>0 and s.canlarva(tp) and Duel.SelectYesNo(tp,aux.Stringid(id,1)) then
				Duel.BreakEffect()
				s.spawn(e,tp,1)
			end
			--Apply the Extra Deck restriction only when the Continuous Trap condition is met.
			s.lock(e,tp)
		end
	end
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
			e2:SetDescription(aux.Stringid(id,2))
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
	e1:SetDescription(aux.Stringid(id,3))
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
